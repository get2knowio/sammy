//! The two TLS configurations of the link and its bounded lines (contracts/link-protocol.md §1
//! and §2). TLS 1.3 only. Each side's trust store holds exactly the other's certificate, and
//! the library's ordinary verifiers do the checking: there is no hand-written verifier and no
//! `dangerous` configuration. Nothing is resumed, so every connection is verified in full.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use rustls::client::Resumption;
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::server::{NoServerSessionStorage, WebPkiClientVerifier};
use rustls::{ClientConfig, RootCertStore, ServerConfig};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio_rustls::TlsConnector;

pub use tokio_rustls::TlsAcceptor;
pub use tokio_rustls::client::TlsStream as ClientStream;
pub use tokio_rustls::server::TlsStream as ServerStream;

use crate::frame::{BadFrame, Frame, MAX_FRAME_BYTES, Opaque};
use crate::identity::{GATEWAY_NAME, Identity, IdentityError};

/// The most bytes of frames that may wait to be written on a link.
pub const MAX_HELD_BYTES: usize = 8 * 1024 * 1024;
/// What a waiting frame is counted as besides its text.
const FRAME_COST: usize = 64;
/// The longest a connection, a handshake, the first frames or one write may take.
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(20);

fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

fn roots<'a>(
    certificates: impl IntoIterator<Item = &'a CertificateDer<'static>>,
) -> Result<Arc<RootCertStore>, IdentityError> {
    let mut store = RootCertStore::empty();
    for certificate in certificates {
        store.add(certificate.clone()).map_err(|_| IdentityError)?;
    }
    Ok(Arc::new(store))
}

/// The device's side: it trusts `gateway` alone, and presents `identity` if it has one.
pub fn device_config(
    gateway: &CertificateDer<'static>,
    identity: Option<&Identity>,
) -> Result<Arc<ClientConfig>, IdentityError> {
    let builder = ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|_| IdentityError)?
        .with_root_certificates(roots([gateway])?);
    let mut config = match identity {
        Some(identity) => builder
            .with_client_auth_cert(vec![identity.certificate().clone()], identity.key())
            .map_err(|_| IdentityError)?,
        None => builder.with_no_client_auth(),
    };
    config.resumption = Resumption::disabled();
    Ok(Arc::new(config))
}

/// The gateway's side: client authentication is optional, against `devices` alone. With no
/// device it is not offered at all.
pub fn gateway_config(
    identity: &Identity,
    devices: &[CertificateDer<'static>],
) -> Result<Arc<ServerConfig>, IdentityError> {
    let builder = ServerConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|_| IdentityError)?;
    let builder = if devices.is_empty() {
        builder.with_no_client_auth()
    } else {
        let verifier = WebPkiClientVerifier::builder_with_provider(roots(devices)?, provider())
            .allow_unauthenticated()
            .build()
            .map_err(|_| IdentityError)?;
        builder.with_client_cert_verifier(verifier)
    };
    let mut config = builder
        .with_single_cert(vec![identity.certificate().clone()], identity.key())
        .map_err(|_| IdentityError)?;
    config.session_storage = Arc::new(NoServerSessionStorage {});
    config.send_tls13_tickets = 0;
    Ok(Arc::new(config))
}

/// Connects to the gateway and completes the handshake. The peer's certificate must be
/// `gateway` itself, not merely one its key signed. Nothing of the protocol is sent here.
pub async fn connect(
    address: SocketAddr,
    config: Arc<ClientConfig>,
    gateway: &CertificateDer<'static>,
) -> io::Result<ClientStream<TcpStream>> {
    let name = ServerName::try_from(GATEWAY_NAME).map_err(io::Error::other)?;
    let attempt = async {
        let tcp = TcpStream::connect(address).await?;
        let stream = TlsConnector::from(config).connect(name, tcp).await?;
        let presented = stream.get_ref().1.peer_certificates();
        if presented.and_then(|chain| chain.first()) == Some(gateway) {
            Ok(stream)
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "another certificate",
            ))
        }
    };
    tokio::time::timeout(HANDSHAKE_TIMEOUT, attempt)
        .await
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
}

/// Whether the other side said it will not take this certificate.
pub fn is_certificate_refusal(error: &io::Error) -> bool {
    use rustls::AlertDescription as Alert;
    let cause = error
        .get_ref()
        .and_then(|c| c.downcast_ref::<rustls::Error>());
    matches!(
        cause,
        Some(rustls::Error::AlertReceived(
            Alert::UnknownCA
                | Alert::BadCertificate
                | Alert::CertificateUnknown
                | Alert::CertificateRevoked
                | Alert::UnsupportedCertificate
                | Alert::DecryptError
                | Alert::AccessDenied
        ))
    )
}

/// Why no further frame can be read.
#[derive(Debug)]
pub enum ReadError {
    /// The connection failed.
    Io(io::Error),
    /// An oversized line, or one that is not a frame.
    Bad,
}

impl From<BadFrame> for ReadError {
    fn from(_: BadFrame) -> Self {
        Self::Bad
    }
}

/// Reads bounded lines. [`FrameReader::line`] can be dropped at any await and called again
/// without losing a byte, so it can be one branch of a `select!`.
pub struct FrameReader<R> {
    reader: BufReader<R>,
    partial: Vec<u8>,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    /// A reader over `stream`.
    pub fn new(stream: R) -> Self {
        Self {
            reader: BufReader::new(stream),
            partial: Vec::new(),
        }
    }

    /// The next line without its line feed, or `None` at the end. A line over the bound is
    /// [`ReadError::Bad`] as soon as it passes it.
    pub async fn line(&mut self) -> Result<Option<Vec<u8>>, ReadError> {
        next_line(&mut self.reader, &mut self.partial).await
    }

    /// The next frame, or `None` at the end.
    pub async fn frame(&mut self) -> Result<Option<Frame>, ReadError> {
        match self.line().await? {
            Some(line) => Ok(Some(Frame::decode(&line)?)),
            None => Ok(None),
        }
    }
}

async fn next_line(
    reader: &mut (impl AsyncBufRead + Unpin),
    partial: &mut Vec<u8>,
) -> Result<Option<Vec<u8>>, ReadError> {
    loop {
        let available = reader.fill_buf().await.map_err(ReadError::Io)?;
        if available.is_empty() {
            // Bytes without a line feed are not a frame.
            return Ok(None);
        }
        let end = available.iter().position(|byte| *byte == b'\n');
        let taken = end.unwrap_or(available.len());
        if partial.len() + taken > MAX_FRAME_BYTES {
            return Err(ReadError::Bad);
        }
        partial.extend_from_slice(&available[..taken]);
        let used = end.map_or(taken, |end| end + 1);
        reader.consume(used);
        if end.is_some() {
            return Ok(Some(std::mem::take(partial)));
        }
    }
}

/// Writes `line` and a line feed, and flushes, within [`HANDSHAKE_TIMEOUT`].
pub async fn write_line(writer: &mut (impl AsyncWrite + Unpin), line: &[u8]) -> io::Result<()> {
    let write = async {
        writer.write_all(line).await?;
        writer.write_all(b"\n").await?;
        writer.flush().await
    };
    tokio::time::timeout(HANDSHAKE_TIMEOUT, write)
        .await
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
}

/// The sending end of a link's queue of frames. A peer that does not read cannot make this side
/// hold more than [`MAX_HELD_BYTES`].
#[derive(Clone, Debug)]
pub struct Outbox {
    lines: mpsc::UnboundedSender<Opaque<String>>,
    held: Arc<AtomicUsize>,
}

/// The other end, for [`Queued::write_to`].
#[derive(Debug)]
pub struct Queued {
    lines: mpsc::UnboundedReceiver<Opaque<String>>,
    held: Arc<AtomicUsize>,
}

/// An empty queue.
pub fn outbox() -> (Outbox, Queued) {
    let (sender, receiver) = mpsc::unbounded_channel();
    let held = Arc::new(AtomicUsize::new(0));
    (
        Outbox {
            lines: sender,
            held: Arc::clone(&held),
        },
        Queued {
            lines: receiver,
            held,
        },
    )
}

impl Outbox {
    /// Queues a frame. False if it was not queued: too much is waiting, or nothing is written
    /// any more.
    #[must_use]
    pub fn send(&self, frame: &Frame) -> bool {
        let line = frame.encode();
        let cost = line.len() + FRAME_COST;
        if self.held.fetch_add(cost, Ordering::SeqCst) + cost > MAX_HELD_BYTES {
            self.held.fetch_sub(cost, Ordering::SeqCst);
            return false;
        }
        self.lines.send(Opaque(line)).is_ok()
    }

    /// Waits until nothing is written any more, because a write failed or took too long.
    pub async fn closed(&self) {
        self.lines.closed().await;
    }
}

impl Queued {
    /// Writes what is queued until every [`Outbox`] is dropped or a write fails, then closes the
    /// sending side.
    pub async fn write_to(mut self, mut writer: impl AsyncWrite + Unpin) {
        while let Some(line) = self.lines.recv().await {
            let written = write_line(&mut writer, line.0.as_bytes()).await;
            self.held
                .fetch_sub(line.0.len() + FRAME_COST, Ordering::SeqCst);
            if written.is_err() {
                break;
            }
        }
        // Before the closing, which can take as long as a write.
        drop(self);
        let _ = tokio::time::timeout(HANDSHAKE_TIMEOUT, writer.shutdown()).await;
    }
}

/// Writes one frame.
pub async fn write_frame(writer: &mut (impl AsyncWrite + Unpin), frame: &Frame) -> io::Result<()> {
    write_line(writer, frame.encode().as_bytes()).await
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rustls::{ClientConfig, ServerConfig};
    use tokio::net::TcpListener;

    use super::{
        FRAME_COST, FrameReader, MAX_HELD_BYTES, TlsAcceptor, connect, device_config,
        gateway_config, outbox, write_line,
    };
    use crate::frame::Frame;
    use crate::identity::{DEVICE_NAME, GATEWAY_NAME, Identity};

    fn identity(name: &str) -> Identity {
        Identity::generate(name).expect("an identity")
    }

    /// One handshake on a loopback port. The server sends one line to an accepted client.
    /// Gives whether the server accepted, the number of certificates it saw, and the line
    /// the client read.
    async fn handshake(
        server: Arc<ServerConfig>,
        client: Arc<ClientConfig>,
        pinned: &Identity,
    ) -> (bool, usize, Option<Vec<u8>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bound");
        let address = listener.local_addr().expect("an address");
        let accepting = tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.expect("accepted");
            match TlsAcceptor::from(server).accept(tcp).await {
                Ok(mut stream) => {
                    let seen = stream.get_ref().1.peer_certificates().map_or(0, <[_]>::len);
                    let _ = write_line(&mut stream, b"ok").await;
                    (true, seen)
                }
                Err(_) => (false, 0),
            }
        });
        let line = match connect(address, client, pinned.certificate()).await {
            Ok(stream) => FrameReader::new(stream).line().await.ok().flatten(),
            Err(_) => None,
        };
        let (accepted, seen) = accepting.await.expect("the server ends");
        (accepted, seen, line)
    }

    #[tokio::test]
    async fn a_queue_is_bounded_and_says_when_nothing_is_written() {
        let cost = Frame::Retired.encode().len() + FRAME_COST;
        let (sender, queued) = outbox();
        let sent = (0..=MAX_HELD_BYTES / cost)
            .filter(|_| sender.send(&Frame::Retired))
            .count();
        assert_eq!(sent, MAX_HELD_BYTES / cost);
        // Written, it holds nothing and takes as much again.
        let (near, far) = tokio::io::duplex(1 << 16);
        let writing = tokio::spawn(queued.write_to(near));
        let mut reader = FrameReader::new(far);
        for _ in 0..sent {
            assert!(matches!(reader.frame().await, Ok(Some(Frame::Retired))));
        }
        assert!(sender.send(&Frame::Retired));
        assert!(matches!(reader.frame().await, Ok(Some(Frame::Retired))));
        // The peer goes: the next write fails, and the sender is told.
        drop(reader);
        assert!(sender.send(&Frame::Retired));
        sender.closed().await;
        assert!(!sender.send(&Frame::Retired));
        writing.await.expect("ended");
    }

    #[tokio::test]
    async fn each_side_accepts_the_others_certificate_alone() {
        let gateway = identity(GATEWAY_NAME);
        let (paired, other) = (identity(DEVICE_NAME), identity(DEVICE_NAME));
        let server = gateway_config(&gateway, &[paired.certificate().clone()]).expect("server");
        let client =
            |who: Option<&Identity>| device_config(gateway.certificate(), who).expect("client");
        let ok = Some(b"ok".to_vec());
        assert_eq!(
            handshake(Arc::clone(&server), client(Some(&paired)), &gateway).await,
            (true, 1, ok.clone())
        );
        assert_eq!(
            handshake(Arc::clone(&server), client(Some(&other)), &gateway).await,
            (false, 0, None)
        );
        // A connection without a certificate is accepted as such.
        assert_eq!(
            handshake(Arc::clone(&server), client(None), &gateway).await,
            (true, 0, ok.clone())
        );
        // With no pairing no client authentication is offered: a certificate is never sent.
        let empty = gateway_config(&gateway, &[]).expect("server");
        assert_eq!(
            handshake(empty, client(Some(&other)), &gateway).await,
            (true, 0, ok)
        );
        // A client that holds another gateway's certificate fails before sending a byte.
        let stranger = identity(GATEWAY_NAME);
        let wrong = device_config(stranger.certificate(), Some(&paired)).expect("client");
        assert_eq!(handshake(server, wrong, &stranger).await, (false, 0, None));
    }
}
