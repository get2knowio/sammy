//! `run`: the outbound link, and the requests on it (contracts/link-protocol.md §4 to §7). The
//! device listens on nothing. Each accepted request has one bridge of its own, which is killed
//! when the request is cancelled or out of time, when the link ends and when the pairing goes.
//! Nothing of a link is kept for the next one.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use sammy_remote_link::frame::{Description, Frame, Opaque, Why};
use sammy_remote_link::identity::certificate_from_base64;
use sammy_remote_link::tls::{
    FrameReader, HANDSHAKE_TIMEOUT, ReadError, connect, device_config, is_certificate_refusal,
    outbox, write_frame,
};
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{mpsc, watch};
use tokio::task::AbortHandle;
use tokio::time::Instant;

use crate::bridge::{self, BridgeError};
use crate::cli::Service;
use crate::describe::{describe, platform};
use crate::diag::{self, Line, Outcome};
use crate::request::{LinkState, Verdict, mcp_line, parse_reply};
use crate::state::{self, Pairing, StateError};

const EXIT_OK: u8 = 0;
const EXIT_UNREADABLE: u8 = 66;
const EXIT_STATE: u8 = 73;
const EXIT_REFUSED: u8 = 77;

/// The delay before the first reconnection; it doubles up to the longest.
const FIRST_DELAY: Duration = Duration::from_millis(100);
const LONGEST_DELAY: Duration = Duration::from_secs(5);
/// How many times in a row the gateway may close a new connection before `welcome` before it is
/// taken to refuse the certificate. A gateway with no paired device closes without a TLS alert,
/// and one that is stopping can close once.
const REFUSALS: u32 = 3;

#[derive(Default)]
struct Counts {
    requests: AtomicU64,
    bridges: AtomicU64,
}

/// Why `run` ends, or tries again.
enum Ended {
    /// Standard input ended.
    Stopped,
    /// The pairing is retired or its record is gone.
    Retired,
    /// The link was lost.
    Lost,
}

/// Why no link came up.
enum NoLink {
    /// The gateway could not be reached, or was not the one paired.
    Unreachable,
    /// The gateway closed the new connection.
    Closed,
    /// The gateway said it will not take the certificate.
    Refused,
}

/// Turns true when standard input ends.
fn input_end() -> watch::Receiver<bool> {
    let (sender, receiver) = watch::channel(false);
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
        let _ = sender.send(true);
    });
    receiver
}

async fn ended(input: &mut watch::Receiver<bool>) {
    // An error means the reading thread is gone, which is the end too.
    let _ = input.wait_for(|ended| *ended).await;
}

/// Serves until standard input ends or the pairing goes; gives the exit status.
pub async fn run(directory: &Path, service: &Service) -> u8 {
    match state::load(directory) {
        Ok(Some(_)) => {}
        Ok(None) => {
            diag::emit(Line::StateNotUsable);
            return EXIT_UNREADABLE;
        }
        Err(error) => return state_status(error),
    }
    let counts = Arc::new(Counts::default());
    let mut input = input_end();
    let mut delay = FIRST_DELAY;
    let mut closed_in_a_row = 0;
    let status = loop {
        if !state::is_paired(directory) {
            diag::emit(Line::PairingRetired);
            break EXIT_OK;
        }
        let (pairing, identity) = match state::load(directory) {
            Ok(Some(loaded)) => loaded,
            Ok(None) => continue,
            Err(error) => break state_status(error),
        };
        let attempt = open(&pairing, &identity, service);
        let opened = tokio::select! {
            () = ended(&mut input) => break EXIT_OK,
            opened = attempt => opened,
        };
        match opened {
            Ok((reader, writer, connection)) => {
                delay = FIRST_DELAY;
                closed_in_a_row = 0;
                diag::emit(Line::LinkUp);
                let link = LinkState::new(connection, pairing.device.clone());
                let paired = || state::is_still(directory, &pairing);
                let end = serve(reader, writer, link, &paired, service, &counts, &mut input).await;
                diag::emit(Line::LinkDown);
                match end {
                    Ended::Stopped => break EXIT_OK,
                    Ended::Retired => {
                        diag::emit(Line::PairingRetired);
                        break EXIT_OK;
                    }
                    Ended::Lost => {}
                }
            }
            Err(NoLink::Unreachable) => closed_in_a_row = 0,
            Err(NoLink::Refused) => {
                diag::emit(Line::LinkRefused);
                break EXIT_REFUSED;
            }
            Err(NoLink::Closed) => {
                diag::emit(Line::LinkRefused);
                closed_in_a_row += 1;
                if closed_in_a_row >= REFUSALS {
                    break EXIT_REFUSED;
                }
            }
        }
        tokio::select! {
            () = ended(&mut input) => break EXIT_OK,
            () = tokio::time::sleep(delay) => {}
        }
        delay = (delay * 2).min(LONGEST_DELAY);
    };
    diag::emit(Line::Stopped {
        requests: counts.requests.load(Ordering::SeqCst),
        bridges: counts.bridges.load(Ordering::SeqCst),
    });
    status
}

fn state_status(error: StateError) -> u8 {
    match error {
        StateError::NotRestricted => {
            diag::emit(Line::StateNotRestricted);
            EXIT_STATE
        }
        StateError::Malformed => {
            diag::emit(Line::StateNotUsable);
            EXIT_UNREADABLE
        }
        StateError::Failed => {
            diag::emit(Line::StateNotUsable);
            EXIT_STATE
        }
    }
}

type Reader = FrameReader<Box<dyn AsyncRead + Send + Unpin>>;
type Writer = Box<dyn AsyncWrite + Send + Unpin>;

/// Connects, greets and reads `welcome`. The link is up only then.
async fn open(
    pairing: &Pairing,
    identity: &sammy_remote_link::identity::Identity,
    service: &Service,
) -> Result<(Reader, Writer, String), NoLink> {
    // A service that cannot be asked now is described with no tools.
    let description = describe(service).await.unwrap_or_else(|_| Description {
        platform: platform(),
        tools: Vec::new(),
    });
    let gateway =
        certificate_from_base64(&pairing.gateway_certificate).map_err(|_| NoLink::Unreachable)?;
    let config = device_config(&gateway, Some(identity)).map_err(|_| NoLink::Unreachable)?;
    let stream = connect(pairing.gateway, config, &gateway)
        .await
        .map_err(|_| NoLink::Unreachable)?;
    let (read, write) = tokio::io::split(stream);
    let mut reader: Reader = FrameReader::new(Box::new(read));
    let mut writer: Writer = Box::new(write);
    let hello = Frame::Hello {
        device: pairing.device.clone(),
        description,
    };
    let welcome = async {
        write_frame(&mut writer, &hello)
            .await
            .map_err(ReadError::Io)?;
        reader.frame().await
    };
    match tokio::time::timeout(HANDSHAKE_TIMEOUT, welcome).await {
        Ok(Ok(Some(Frame::Welcome {
            connection,
            pairing: named,
        }))) if named == pairing.pairing => Ok((reader, writer, connection)),
        Ok(Err(ReadError::Io(error))) if is_certificate_refusal(&error) => Err(NoLink::Refused),
        Ok(_) => Err(NoLink::Closed),
        Err(_) => Err(NoLink::Unreachable),
    }
}

/// How one request's exchange ended.
enum Exchanged {
    Reply(Value),
    Expired,
    Failed(Why),
}

struct Running {
    task: AbortHandle,
    deadline: Instant,
}

/// The requests of one link. Dropping it stops every bridge.
#[derive(Default)]
struct Requests(HashMap<String, Running>);

impl Drop for Requests {
    fn drop(&mut self) {
        for running in self.0.values() {
            running.task.abort();
        }
    }
}

fn outcome_of(why: Why) -> Outcome {
    match why {
        Why::BadCode | Why::Retired => Outcome::Retired,
        Why::WrongConnection => Outcome::WrongConnection,
        Why::WrongDevice => Outcome::WrongDevice,
        Why::Replayed => Outcome::Replayed,
        Why::Busy => Outcome::Busy,
        Why::Expired => Outcome::Expired,
        Why::ServiceUnavailable => Outcome::ServiceUnavailable,
        Why::ServiceFailure => Outcome::ServiceFailure,
        Why::Unsupported => Outcome::Unsupported,
    }
}

/// The exchange of one request, within its time.
async fn ask(
    service: Service,
    call: Option<(String, Value)>,
    deadline: Instant,
    counts: Arc<Counts>,
) -> Exchanged {
    let Some(line) = mcp_line(call.as_ref().map(|(tool, args)| (tool.as_str(), args))) else {
        return Exchanged::Failed(Why::ServiceFailure);
    };
    let exchange = bridge::exchange(&service, &line, Some(&counts.bridges));
    // When the time runs out the exchange is dropped, which kills its bridge.
    match tokio::time::timeout_at(deadline, exchange).await {
        Err(_) => Exchanged::Expired,
        Ok(Ok(reply)) => {
            parse_reply(&reply).map_or(Exchanged::Failed(Why::ServiceFailure), Exchanged::Reply)
        }
        Ok(Err(BridgeError::Unsupported)) => Exchanged::Failed(Why::Unsupported),
        Ok(Err(BridgeError::Unavailable)) => Exchanged::Failed(Why::ServiceUnavailable),
        Ok(Err(BridgeError::Failure)) => Exchanged::Failed(Why::ServiceFailure),
    }
}

/// Serves one link until it ends. `paired` says whether the link's own pairing still exists.
async fn serve(
    mut reader: Reader,
    writer: Writer,
    mut link: LinkState,
    paired: &impl Fn() -> bool,
    service: &Service,
    counts: &Arc<Counts>,
    input: &mut watch::Receiver<bool>,
) -> Ended {
    // Writing has a task of its own, so that a full connection cannot stop the reading.
    let (send, queued) = outbox();
    let mut writing = tokio::spawn(queued.write_to(writer));
    let (done_sender, mut done) = mpsc::unbounded_channel::<(String, Exchanged)>();
    let mut requests = Requests::default();
    // False, here and below, if the gateway does not take the answers: the link is then lost.
    let refuse = |id: String, why: Why| {
        diag::emit(Line::Request(outcome_of(why)));
        send.send(&Frame::Refused { id: Some(id), why })
    };

    let end = loop {
        let frame = tokio::select! {
            () = ended(input) => break Ended::Stopped,
            () = send.closed() => break Ended::Lost,
            Some((id, exchanged)) = done.recv() => {
                // A request cancelled meanwhile is no longer there: nothing is sent.
                let Some(running) = requests.0.remove(&id) else {
                    continue;
                };
                let sent = match exchanged {
                    Exchanged::Expired => refuse(id, Why::Expired),
                    Exchanged::Failed(why) => refuse(id, why),
                    Exchanged::Reply(reply) => {
                        // The last check: the pairing still exists and there is time left. The
                        // link is this one.
                        if !paired() {
                            diag::emit(Line::Request(Outcome::Dropped));
                            break Ended::Retired;
                        }
                        if Instant::now() >= running.deadline {
                            refuse(id, Why::Expired)
                        } else {
                            diag::emit(Line::Request(Outcome::Answered));
                            send.send(&Frame::Result {
                                id,
                                connection: link.connection().to_owned(),
                                reply: Opaque(reply),
                            })
                        }
                    }
                };
                if !sent {
                    break Ended::Lost;
                }
                continue;
            }
            frame = reader.frame() => frame,
        };
        let (id, connection, device, ttl_ms, call) = match frame {
            Ok(Some(Frame::List {
                id,
                connection,
                device,
                ttl_ms,
            })) => (id, connection, device, ttl_ms, None),
            Ok(Some(Frame::Call {
                id,
                connection,
                device,
                ttl_ms,
                tool,
                arguments,
            })) => (id, connection, device, ttl_ms, Some((tool, arguments.0))),
            Ok(Some(Frame::Cancel { id })) => {
                if let Some(running) = requests.0.remove(&id) {
                    running.task.abort();
                    diag::emit(Line::Request(Outcome::Cancelled));
                }
                continue;
            }
            Ok(Some(Frame::Retired)) => break Ended::Retired,
            // Anything else, a bad frame included, closes the link.
            _ => break Ended::Lost,
        };
        let deadline = Instant::now() + Duration::from_millis(ttl_ms);
        counts.requests.fetch_add(1, Ordering::SeqCst);
        match link.check(&connection, &device, &id, paired(), requests.0.len()) {
            Verdict::Accept => {
                let task = {
                    let (service, counts) = (service.clone(), Arc::clone(counts));
                    let (done, id) = (done_sender.clone(), id.clone());
                    tokio::spawn(async move {
                        let exchanged = ask(service, call, deadline, counts).await;
                        let _ = done.send((id, exchanged));
                    })
                };
                requests.0.insert(
                    id,
                    Running {
                        task: task.abort_handle(),
                        deadline,
                    },
                );
            }
            Verdict::Refuse(why) => {
                let sent = refuse(id, why);
                if why == Why::Retired {
                    break Ended::Retired;
                }
                if !sent {
                    break Ended::Lost;
                }
            }
            Verdict::CloseLink => break Ended::Lost,
        }
    };
    drop(requests);
    // What is queued is sent, then the link is closed; a gateway that does not read it does not
    // keep the connection.
    drop(send);
    if tokio::time::timeout(Duration::from_secs(5), &mut writing)
        .await
        .is_err()
    {
        writing.abort();
    }
    end
}
