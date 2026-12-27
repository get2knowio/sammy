//! The link address: enrolment on a connection without a certificate, a link on a connection
//! with a paired one (contracts/link-protocol.md §3, §4 and §9). The registry and the live
//! links sit behind one lock; no await is made while it is held.
//!
//! A request is sent once, on one link, and is never kept for a later one.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use sammy_remote_link::frame::{Description, Frame, Opaque, Why};
use sammy_remote_link::identity::{Identity, random_hex};
use sammy_remote_link::tls::{
    FrameReader, HANDSHAKE_TIMEOUT, Outbox, TlsAcceptor, gateway_config, outbox, write_frame,
};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

use crate::diag::{self, Line};
use crate::registry::{PairingId, Registry};
use crate::state::State;

/// What a device answered one request with.
pub enum Answer {
    /// The service's reply: an object with `result` or `error`.
    Result(Value),
    /// A refusal.
    Refused(Why),
}

/// One live link. Removing it from the table closes it.
struct Link {
    serial: u64,
    connection: String,
    sender: Outbox,
    /// Dropped with the link, which ends the link's reading.
    _closed: oneshot::Sender<()>,
    pending: HashMap<String, oneshot::Sender<Answer>>,
    /// Requests no longer awaited: a late or second answer for one is dropped.
    finished: HashSet<String>,
}

#[derive(Default)]
struct Inner {
    registry: Registry,
    links: HashMap<PairingId, Link>,
    descriptions: HashMap<PairingId, Description>,
    serial: u64,
    /// The registry has a change that `pairings.json` has not.
    unsaved: bool,
}

/// What became of an operator's change to a pairing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    /// In force and stored.
    Stored,
    /// In force, and lost if the gateway stops before a later change is stored.
    NotStored,
    /// No active pairing has the identifier.
    Unknown,
}

/// What the gateway knows. Shared by the operator's channel, the link and the HTTP side.
pub struct Gateway {
    inner: Mutex<Inner>,
    state: State,
    identity: Identity,
    /// The deadline of each request.
    pub deadline: Duration,
    /// HTTP requests answered.
    pub requests: AtomicU64,
    /// Connections accepted on the link address.
    pub connections: AtomicU64,
    /// `list` and `call` frames sent.
    pub frames: AtomicU64,
}

impl fmt::Debug for Gateway {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Gateway(..)")
    }
}

/// Writes one line of the operator's channel, standard output.
pub fn tell_operator(line: &Value) {
    let text = format!("{line}\n");
    let mut out = std::io::stdout().lock();
    // An operator who no longer reads cannot be told anything.
    let _ = out.write_all(text.as_bytes()).and_then(|()| out.flush());
}

/// A request that has been sent. Dropping it before an answer cancels it on the link.
pub struct Sent {
    gateway: Arc<Gateway>,
    pairing: PairingId,
    serial: u64,
    id: String,
    /// The answer; an error means the link was lost.
    pub answer: oneshot::Receiver<Answer>,
}

impl fmt::Debug for Sent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sent(..)")
    }
}

impl Drop for Sent {
    fn drop(&mut self) {
        let mut inner = self.gateway.lock();
        if let Some(link) = inner.links.get_mut(&self.pairing)
            && link.serial == self.serial
            && link.pending.remove(&self.id).is_some()
        {
            link.finished.insert(self.id.clone());
            let _ = link.sender.send(&Frame::Cancel {
                id: self.id.clone(),
            });
        }
    }
}

/// The request to forward.
pub enum Forward {
    /// A tool listing.
    List,
    /// A call.
    Call {
        /// The tool.
        tool: String,
        /// Its arguments.
        arguments: Value,
    },
}

impl Gateway {
    /// A gateway over its opened state.
    pub fn new(state: State, identity: Identity, registry: Registry, deadline: Duration) -> Self {
        Self {
            inner: Mutex::new(Inner {
                registry,
                ..Inner::default()
            }),
            state,
            identity,
            deadline,
            requests: AtomicU64::new(0),
            connections: AtomicU64::new(0),
            frames: AtomicU64::new(0),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The gateway's certificate in base64 and its fingerprint.
    pub fn certificate(&self) -> (String, String) {
        (
            self.identity.certificate_base64(),
            sammy_remote_link::identity::sha256_hex(self.identity.certificate()),
        )
    }

    /// The pairing a credential selects, if active.
    pub fn pairing_of(&self, credential: &str) -> Option<PairingId> {
        self.lock().registry.by_credential(credential)
    }

    /// Whether the pairing's allow-list lets the tool through.
    pub fn allows(&self, pairing: PairingId, tool: &str) -> bool {
        self.lock()
            .registry
            .get(pairing.number())
            .is_some_and(|p| p.active && p.allows(tool))
    }

    /// Sends one request on the pairing's link, once. `None` if there is no link: nothing is
    /// kept for later.
    pub fn send(self: &Arc<Self>, pairing: PairingId, request: Forward) -> Option<Sent> {
        let id = random_hex(16).ok()?;
        let mut inner = self.lock();
        let device = inner.registry.get(pairing.number())?.device.clone();
        let link = inner.links.get_mut(&pairing)?;
        let connection = link.connection.clone();
        let ttl_ms = u64::try_from(self.deadline.as_millis()).ok()?;
        let frame = match request {
            Forward::List => Frame::List {
                id: id.clone(),
                connection,
                device,
                ttl_ms,
            },
            Forward::Call { tool, arguments } => Frame::Call {
                id: id.clone(),
                connection,
                device,
                ttl_ms,
                tool,
                arguments: Opaque(arguments),
            },
        };
        // A frame the device could not decode is not sent.
        if Frame::decode(frame.encode().as_bytes()).is_err() {
            return None;
        }
        let (answer_to, answer) = oneshot::channel();
        if !link.sender.send(&frame) {
            return None;
        }
        self.frames.fetch_add(1, Ordering::SeqCst);
        link.pending.insert(id.clone(), answer_to);
        Some(Sent {
            gateway: Arc::clone(self),
            pairing,
            serial: link.serial,
            id,
            answer,
        })
    }

    /// The operator's `offer`: a new code and everything the device needs.
    pub fn offer(&self, link_address: std::net::SocketAddr) -> Option<Value> {
        let code = random_hex(16).ok()?;
        self.lock().registry.offer(&code, Instant::now());
        let (certificate, fingerprint) = self.certificate();
        Some(json!({ "offer": {
            "link": link_address.to_string(),
            "certificate": certificate,
            "fingerprint": fingerprint,
            "code": code,
            "expires_s": crate::registry::CODE_LIFETIME.as_secs(),
        } }))
    }

    /// The operator's `list`.
    pub fn list(&self) -> Value {
        let inner = self.lock();
        let pairings: Vec<Value> = inner
            .registry
            .iter()
            .map(|(id, p)| {
                json!({
                    "pairing": id.name(),
                    "device": p.device,
                    "state": if p.active { "active" } else { "retired" },
                    "connected": inner.links.contains_key(&id),
                    "allow": p.allow,
                    "description": inner.descriptions.get(&id).map(Description::to_value),
                })
            })
            .collect();
        json!({ "pairings": pairings })
    }

    fn save(&self, inner: &mut Inner) -> Applied {
        inner.unsaved = self.state.save(&inner.registry).is_err();
        if inner.unsaved {
            diag::emit(Line::StateNotUsable);
            Applied::NotStored
        } else {
            Applied::Stored
        }
    }

    /// The operator's `allow`.
    pub fn set_allow(&self, pairing: PairingId, allow: Option<Vec<String>>) -> Applied {
        let mut inner = self.lock();
        if inner.registry.set_allow(pairing, allow) {
            self.save(&mut inner)
        } else {
            Applied::Unknown
        }
    }

    /// The operator's `retire`: the record is kept as retired, the link is told and closed, and
    /// requests in flight fail. Given again after a retirement that was not stored, it stores it.
    pub fn retire(&self, pairing: PairingId) -> Applied {
        let mut inner = self.lock();
        if !inner.registry.retire(pairing) {
            return if inner.unsaved && inner.registry.get(pairing.number()).is_some() {
                self.save(&mut inner)
            } else {
                Applied::Unknown
            };
        }
        let applied = self.save(&mut inner);
        diag::emit(Line::Retired);
        if let Some(link) = inner.links.get(&pairing) {
            let _ = link.sender.send(&Frame::Retired);
        }
        Self::drop_link(&mut inner, pairing);
        applied
    }

    /// Removes a link, which closes it and fails what waits on it.
    fn drop_link(inner: &mut Inner, pairing: PairingId) {
        if inner.links.remove(&pairing).is_some() {
            diag::emit(Line::LinkDown);
            tell_operator(&json!({ "link": { "pairing": pairing.name(), "state": "down" } }));
        }
    }

    /// Closes every link.
    pub fn close(&self) {
        self.lock().links.clear();
    }

    /// Enrols a device that presented a code. The credential is printed here, once.
    fn enrol(&self, code: &str, device: &str, certificate: &str) -> Option<PairingId> {
        let credential = random_hex(32).ok()?;
        let mut inner = self.lock();
        let id = inner
            .registry
            .enrol(code, Instant::now(), device, certificate, &credential)
            .ok()?;
        if self.save(&mut inner) != Applied::Stored {
            inner.registry.retire(id);
            return None;
        }
        diag::emit(Line::Paired);
        tell_operator(&json!({ "paired": {
            "pairing": id.name(),
            "device": device,
            "credential": credential,
        } }));
        Some(id)
    }

    /// An answer from the link numbered `serial`. False closes the link: the answer names a
    /// request this link never had, or another connection.
    fn answered(
        &self,
        pairing: PairingId,
        serial: u64,
        id: &str,
        connection: Option<&str>,
        answer: Answer,
    ) -> bool {
        let mut inner = self.lock();
        let Some(link) = inner.links.get_mut(&pairing) else {
            return false;
        };
        if link.serial != serial || connection.is_some_and(|c| c != link.connection) {
            return false;
        }
        match link.pending.remove(id) {
            Some(waiting) => {
                link.finished.insert(id.to_owned());
                // Nobody waits any more: the answer is dropped.
                let _ = waiting.send(answer);
                true
            }
            None => link.finished.contains(id),
        }
    }
}

/// Accepts connections for as long as the runtime lives.
pub async fn serve(listener: TcpListener, gateway: Arc<Gateway>) {
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        gateway.connections.fetch_add(1, Ordering::SeqCst);
        tokio::spawn(connection(stream, Arc::clone(&gateway)));
    }
}

/// Handshakes against the pairings as they are now, then enrols or serves a link.
async fn connection(stream: TcpStream, gateway: Arc<Gateway>) {
    let devices = gateway.lock().registry.active_certificates();
    let Ok(config) = gateway_config(&gateway.identity, &devices) else {
        diag::emit(Line::LinkRefused);
        return;
    };
    let accept = TlsAcceptor::from(config).accept(stream);
    let Ok(Ok(stream)) = tokio::time::timeout(HANDSHAKE_TIMEOUT, accept).await else {
        diag::emit(Line::LinkRefused);
        return;
    };
    let certificate = stream
        .get_ref()
        .1
        .peer_certificates()
        .and_then(|chain| chain.first())
        .cloned();
    let (read, mut write) = tokio::io::split(stream);
    let mut reader = FrameReader::new(read);
    let first = tokio::time::timeout(HANDSHAKE_TIMEOUT, reader.frame()).await;
    let Ok(Ok(Some(first))) = first else {
        diag::emit(Line::LinkRefused);
        return;
    };
    match (certificate, first) {
        (
            None,
            Frame::Enrol {
                code,
                device,
                certificate,
            },
        ) => {
            let answer = match gateway.enrol(&code.0, &device, &certificate) {
                Some(id) => Frame::Enrolled { pairing: id.name() },
                None => Frame::Refused {
                    id: None,
                    why: Why::BadCode,
                },
            };
            let _ = write_frame(&mut write, &answer).await;
            let _ = tokio::time::timeout(HANDSHAKE_TIMEOUT, write.shutdown()).await;
        }
        (
            Some(certificate),
            Frame::Hello {
                device,
                description,
            },
        ) => {
            let Ok(connection) = random_hex(16) else {
                return;
            };
            let (sender, frames) = outbox();
            let outbox = sender.clone();
            let (closed_sender, mut closed) = oneshot::channel();
            let registered = {
                let mut inner = gateway.lock();
                let pairing = inner.registry.by_certificate(&certificate).filter(|id| {
                    inner
                        .registry
                        .get(id.number())
                        .is_some_and(|p| p.device == device)
                });
                pairing.map(|pairing| {
                    // A newer link replaces the older one.
                    Gateway::drop_link(&mut inner, pairing);
                    inner.serial += 1;
                    let serial = inner.serial;
                    let _ = sender.send(&Frame::Welcome {
                        connection: connection.clone(),
                        pairing: pairing.name(),
                    });
                    inner.descriptions.insert(pairing, description);
                    inner.links.insert(
                        pairing,
                        Link {
                            serial,
                            connection,
                            sender,
                            _closed: closed_sender,
                            pending: HashMap::new(),
                            finished: HashSet::new(),
                        },
                    );
                    diag::emit(Line::LinkUp);
                    tell_operator(&json!({ "link": { "pairing": pairing.name(), "state": "up" } }));
                    (pairing, serial)
                })
            };
            let Some((pairing, serial)) = registered else {
                diag::emit(Line::LinkRefused);
                return;
            };
            tokio::spawn(frames.write_to(write));
            loop {
                let frame = tokio::select! {
                    biased;
                    _ = &mut closed => break,
                    // The device does not read: nothing could reach it.
                    () = outbox.closed() => break,
                    frame = reader.frame() => frame,
                };
                let keep = match frame {
                    Ok(Some(Frame::Result {
                        id,
                        connection,
                        reply,
                    })) => gateway.answered(
                        pairing,
                        serial,
                        &id,
                        Some(&connection),
                        Answer::Result(reply.0),
                    ),
                    Ok(Some(Frame::Refused { id: Some(id), why })) => {
                        gateway.answered(pairing, serial, &id, None, Answer::Refused(why))
                    }
                    _ => false,
                };
                if !keep {
                    break;
                }
            }
            let mut inner = gateway.lock();
            if inner
                .links
                .get(&pairing)
                .is_some_and(|l| l.serial == serial)
            {
                Gateway::drop_link(&mut inner, pairing);
            }
        }
        _ => diag::emit(Line::LinkRefused),
    }
}
