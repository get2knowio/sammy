//! The two ends of the gateway's HTTP side and of the link that a test drives itself: a remote
//! caller, a gateway that does as the test says and a device that does.

use std::net::SocketAddr;
use std::sync::Arc;

use sammy_remote_link::frame::{Description, Frame, Opaque, Why};
use sammy_remote_link::identity::{
    CertificateDer, DEVICE_NAME, GATEWAY_NAME, Identity, certificate_from_base64, random_hex,
    sha256_hex,
};
use sammy_remote_link::tls::{
    ClientStream, FrameReader, ServerStream, TlsAcceptor, connect, device_config, gateway_config,
    write_frame, write_line,
};
use serde_json::{Value, json};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

use crate::harness::{PATIENCE, request_line};

pub fn runtime() -> Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime")
}

/// What one HTTP request got.
#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub authenticate: Option<String>,
    pub body: String,
}

impl Response {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body)
            .unwrap_or_else(|_| panic!("not JSON: {} {}", self.status, self.body))
    }
}

/// A remote caller that writes its own requests.
pub struct Remote {
    runtime: Runtime,
    url: String,
}

/// A request that has not been answered yet.
pub struct InFlight(JoinHandle<Response>);

impl InFlight {
    /// Closes the caller's connection without waiting for an answer.
    pub fn abandon(self) {
        self.0.abort();
    }
}

impl Remote {
    pub fn new(http: &str) -> Self {
        Self {
            runtime: runtime(),
            url: format!("http://{http}/mcp"),
        }
    }

    fn request(
        &self,
        suffix: &str,
        headers: &[(&str, &str)],
        body: String,
    ) -> impl Future<Output = Response> + Send + 'static {
        let client = reqwest::Client::builder()
            .timeout(PATIENCE)
            .no_proxy()
            .build()
            .expect("a client");
        let mut request = client
            .post(format!("{}{suffix}", self.url))
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .body(body);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        async move {
            let response = request.send().await.expect("an HTTP response");
            let status = response.status().as_u16();
            let authenticate = response
                .headers()
                .get("www-authenticate")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let body = response.text().await.expect("a body");
            Response {
                status,
                authenticate,
                body,
            }
        }
    }

    /// Posts with exactly these headers besides the content types.
    pub fn post(&self, headers: &[(&str, &str)], body: String) -> Response {
        self.runtime.block_on(self.request("", headers, body))
    }

    /// The same, with `suffix` after the path.
    pub fn post_to(&self, suffix: &str, headers: &[(&str, &str)], body: String) -> Response {
        self.runtime.block_on(self.request(suffix, headers, body))
    }

    fn headers(credential: &str, method: &str, name: Option<&str>) -> Vec<(&'static str, String)> {
        let mut headers = vec![
            ("authorization", format!("Bearer {credential}")),
            ("mcp-protocol-version", "2026-07-28".to_owned()),
            ("mcp-method", method.to_owned()),
        ];
        if let Some(name) = name {
            headers.push(("mcp-name", name.to_owned()));
        }
        headers
    }

    fn start(&self, credential: &str, method: &str, name: Option<&str>, extra: &Value) -> InFlight {
        let headers = Self::headers(credential, method, name);
        let headers: Vec<(&str, &str)> = headers.iter().map(|(n, v)| (*n, v.as_str())).collect();
        let request = self.request("", &headers, request_line(method, extra));
        InFlight(self.runtime.spawn(request))
    }

    pub fn finish(&self, waiting: InFlight) -> Value {
        let response = self
            .runtime
            .block_on(async { tokio::time::timeout(PATIENCE, waiting.0).await })
            .expect("an answer in time")
            .expect("the request ran");
        response.json()
    }

    pub fn list(&self, credential: &str) -> Value {
        let waiting = self.start(credential, "tools/list", None, &json!({}));
        self.finish(waiting)
    }

    pub fn start_call(&self, credential: &str, name: &str, arguments: &Value) -> InFlight {
        self.start(
            credential,
            "tools/call",
            Some(name),
            &json!({ "name": name, "arguments": arguments }),
        )
    }

    pub fn call(&self, credential: &str, name: &str, arguments: &Value) -> Value {
        let waiting = self.start_call(credential, name, arguments);
        self.finish(waiting)
    }

    pub fn discover(&self, credential: &str) -> Value {
        let waiting = self.start(credential, "server/discover", None, &json!({}));
        self.finish(waiting)
    }

    /// The names listed.
    pub fn tools(&self, credential: &str) -> Vec<String> {
        let reply = self.list(credential);
        reply["result"]["tools"]
            .as_array()
            .unwrap_or_else(|| panic!("no tools: {reply}"))
            .iter()
            .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
            .collect()
    }
}

/// A request identifier of the protocol's grammar.
pub fn rid(n: u32) -> String {
    format!("{n:032x}")
}

pub fn loopback(address: &str) -> SocketAddr {
    address.parse().expect("an address")
}

// ---------------------------------------------------------------------------------------------
// A gateway and a device that do as a test says
// ---------------------------------------------------------------------------------------------

type ServerSide = tokio::io::WriteHalf<ServerStream<TcpStream>>;
type ClientSide = tokio::io::WriteHalf<ClientStream<TcpStream>>;

/// One side of a live link, held by a test.
pub struct Session<W: AsyncWrite + Unpin> {
    runtime: Arc<Runtime>,
    reader: FrameReader<Box<dyn AsyncRead + Unpin + Send>>,
    writer: W,
    /// The link's connection value.
    pub connection: String,
    /// The device identifier of the link.
    pub device: String,
    /// The pairing identifier.
    pub pairing: String,
    /// Every line received, `hello` or `welcome` first.
    pub lines: Vec<String>,
}

impl<W: AsyncWrite + Unpin> Session<W> {
    /// The next frame, or `None` if the other side closed the link.
    pub fn recv(&mut self) -> Option<Frame> {
        let line = self
            .runtime
            .block_on(async { tokio::time::timeout(PATIENCE, self.reader.line()).await })
            .expect("a frame or the end of the link in time");
        match line {
            Ok(Some(line)) => {
                self.lines.push(String::from_utf8_lossy(&line).into_owned());
                Some(Frame::decode(&line).expect("a frame"))
            }
            Ok(None) | Err(_) => None,
        }
    }

    /// Writes a line as it is. A link that has gone is seen by [`Session::recv`].
    pub fn send_line(&mut self, line: &[u8]) {
        let writer = &mut self.writer;
        let _ = self
            .runtime
            .block_on(async { write_line(writer, line).await });
    }

    pub fn send(&mut self, frame: &Frame) {
        self.send_line(frame.encode().as_bytes());
    }

    /// Reads until the other side closes the link. Gives the frames received meanwhile.
    pub fn closed(&mut self) -> Vec<Frame> {
        std::iter::from_fn(|| self.recv()).collect()
    }

    /// A `call` on this link, by default values.
    pub fn call(&mut self, id: &str, tool: &str, arguments: &Value, ttl_ms: u64) {
        let frame = Frame::Call {
            id: id.to_owned(),
            connection: self.connection.clone(),
            device: self.device.clone(),
            ttl_ms,
            tool: tool.to_owned(),
            arguments: Opaque(arguments.clone()),
        };
        self.send(&frame);
    }

    pub fn list(&mut self, id: &str) {
        let frame = Frame::List {
            id: id.to_owned(),
            connection: self.connection.clone(),
            device: self.device.clone(),
            ttl_ms: 30_000,
        };
        self.send(&frame);
    }

    /// The `result` of `id`: its reply object. Fails on any other frame.
    pub fn result(&mut self, id: &str) -> Value {
        match self.recv() {
            Some(Frame::Result {
                id: got,
                connection,
                reply,
            }) => {
                assert_eq!((got.as_str(), &connection), (id, &self.connection));
                reply.0
            }
            other => panic!("expected the result of {id}: {other:?}"),
        }
    }

    /// The `refused` of `id`. Fails on any other frame.
    pub fn refused(&mut self, id: &str) -> Why {
        match self.recv() {
            Some(Frame::Refused { id: Some(got), why }) => {
                assert_eq!(got, id);
                why
            }
            other => panic!("expected the refusal of {id}: {other:?}"),
        }
    }
}

/// A gateway written over the link's TLS and codec. It has no HTTP side.
pub struct HostileGateway {
    runtime: Arc<Runtime>,
    listener: TcpListener,
    identity: Identity,
    device: Option<CertificateDer<'static>>,
    /// Every line received on any connection.
    pub received: Vec<String>,
}

impl HostileGateway {
    pub fn new() -> Self {
        let runtime = Arc::new(runtime());
        let listener = runtime
            .block_on(TcpListener::bind("127.0.0.1:0"))
            .expect("bound");
        Self {
            runtime,
            listener,
            identity: Identity::generate(GATEWAY_NAME).expect("an identity"),
            device: None,
            received: Vec::new(),
        }
    }

    pub fn offer(&self) -> Value {
        json!({ "offer": {
            "link": self.listener.local_addr().expect("an address").to_string(),
            "certificate": self.identity.certificate_base64(),
            "fingerprint": sha256_hex(self.identity.certificate()),
            "code": random_hex(16).expect("random"),
            "expires_s": 120,
        } })
    }

    #[allow(clippy::type_complexity)]
    fn accept(
        &self,
    ) -> (
        FrameReader<Box<dyn AsyncRead + Unpin + Send>>,
        ServerSide,
        bool,
    ) {
        let devices: Vec<_> = self.device.iter().cloned().collect();
        let config = gateway_config(&self.identity, &devices).expect("a configuration");
        self.runtime
            .block_on(async {
                tokio::time::timeout(PATIENCE, async {
                    let (tcp, _) = self.listener.accept().await.expect("accepted");
                    let stream = TlsAcceptor::from(config)
                        .accept(tcp)
                        .await
                        .expect("a handshake");
                    let certified = stream.get_ref().1.peer_certificates().is_some();
                    let (read, write) = tokio::io::split(stream);
                    let read: Box<dyn AsyncRead + Unpin + Send> = Box::new(read);
                    (FrameReader::new(read), write, certified)
                })
                .await
            })
            .expect("a connection in time")
    }

    /// Takes the next enrolment and accepts it as `p-1`.
    pub fn accept_enrolment(&mut self) {
        let (mut reader, mut write, certified) = self.accept();
        assert!(!certified, "enrolment presents no certificate");
        let line = self
            .runtime
            .block_on(async { tokio::time::timeout(PATIENCE, reader.line()).await })
            .expect("a line in time")
            .expect("read")
            .expect("a line");
        self.received
            .push(String::from_utf8_lossy(&line).into_owned());
        let Ok(Frame::Enrol { certificate, .. }) = Frame::decode(&line) else {
            panic!("not enrol");
        };
        self.device = Some(certificate_from_base64(&certificate).expect("a certificate"));
        let answer = Frame::Enrolled {
            pairing: "p-1".to_owned(),
        };
        self.runtime.block_on(async {
            let _ = write_frame(&mut write, &answer).await;
            let _ = write.shutdown().await;
        });
    }

    /// Takes the next link and reads its `hello`, without answering it.
    pub fn accept_hello(&mut self) -> Session<ServerSide> {
        let (mut reader, writer, certified) = self.accept();
        assert!(certified, "a link presents the paired certificate");
        let line = self
            .runtime
            .block_on(async { tokio::time::timeout(PATIENCE, reader.line()).await })
            .expect("a line in time")
            .expect("read")
            .expect("a line");
        let line = String::from_utf8_lossy(&line).into_owned();
        self.received.push(line.clone());
        let Ok(Frame::Hello { device, .. }) = Frame::decode(line.as_bytes()) else {
            panic!("not hello");
        };
        Session {
            runtime: Arc::clone(&self.runtime),
            reader,
            writer,
            connection: random_hex(16).expect("random"),
            device,
            pairing: "p-1".to_owned(),
            lines: vec![line],
        }
    }

    /// Takes the next link and welcomes it.
    pub fn accept_link(&mut self) -> Session<ServerSide> {
        let mut session = self.accept_hello();
        let welcome = Frame::Welcome {
            connection: session.connection.clone(),
            pairing: session.pairing.clone(),
        };
        session.send(&welcome);
        session
    }
}

impl Default for HostileGateway {
    fn default() -> Self {
        Self::new()
    }
}

/// A device written over the same crate: it holds a paired certificate and no service.
pub struct FakeDevice {
    runtime: Arc<Runtime>,
    pub identity: Identity,
    gateway: CertificateDer<'static>,
    address: SocketAddr,
    pub device: String,
}

impl FakeDevice {
    /// A new identity for the gateway of `offer`; it has not enrolled.
    pub fn new(offer: &Value, device: &str) -> Self {
        let offer = &offer["offer"];
        Self {
            runtime: Arc::new(runtime()),
            identity: Identity::generate(DEVICE_NAME).expect("an identity"),
            gateway: certificate_from_base64(offer["certificate"].as_str().expect("certificate"))
                .expect("a certificate"),
            address: loopback(offer["link"].as_str().expect("a link address")),
            device: device.to_owned(),
        }
    }

    fn connect(&self, identity: Option<&Identity>) -> std::io::Result<ClientStream<TcpStream>> {
        let config = device_config(&self.gateway, identity).expect("a configuration");
        self.runtime
            .block_on(connect(self.address, config, &self.gateway))
    }

    /// Sends one line on a connection, with or without the certificate, and gives the line
    /// that came back before the connection closed.
    pub fn first_exchange(&self, certified: bool, line: &[u8]) -> Option<Vec<u8>> {
        let stream = self.connect(certified.then_some(&self.identity)).ok()?;
        self.runtime.block_on(async {
            let (read, mut write) = tokio::io::split(stream);
            let _ = write_line(&mut write, line).await;
            let mut reader = FrameReader::new(read);
            tokio::time::timeout(PATIENCE, reader.line())
                .await
                .expect("an answer or the end in time")
                .ok()
                .flatten()
        })
    }

    /// Enrols with the code of `offer`.
    pub fn enrol(&self, offer: &Value) -> bool {
        let frame = Frame::Enrol {
            code: Opaque(offer["offer"]["code"].as_str().expect("a code").to_owned()),
            device: self.device.clone(),
            certificate: self.identity.certificate_base64(),
        };
        self.first_exchange(false, frame.encode().as_bytes())
            .is_some_and(|line| matches!(Frame::decode(&line), Ok(Frame::Enrolled { .. })))
    }

    pub fn hello(&self) -> Frame {
        Frame::Hello {
            device: self.device.clone(),
            description: Description {
                platform: "linux-x86_64".to_owned(),
                tools: vec!["mail.search".to_owned()],
            },
        }
    }

    /// Opens a link; `None` if the gateway does not welcome it.
    pub fn link(&self) -> Option<Session<ClientSide>> {
        let stream = self.connect(Some(&self.identity)).ok()?;
        let (read, mut writer) = tokio::io::split(stream);
        let read: Box<dyn AsyncRead + Unpin + Send> = Box::new(read);
        let mut reader = FrameReader::new(read);
        let hello = self.hello();
        let line = self.runtime.block_on(async {
            write_frame(&mut writer, &hello).await.ok()?;
            tokio::time::timeout(PATIENCE, reader.line())
                .await
                .expect("welcome or the end in time")
                .ok()
                .flatten()
        })?;
        let Ok(Frame::Welcome {
            connection,
            pairing,
        }) = Frame::decode(&line)
        else {
            return None;
        };
        Some(Session {
            runtime: Arc::clone(&self.runtime),
            reader,
            writer,
            connection,
            device: self.device.clone(),
            pairing,
            lines: vec![String::from_utf8_lossy(&line).into_owned()],
        })
    }
}
