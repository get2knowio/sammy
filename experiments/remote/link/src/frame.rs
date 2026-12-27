//! The closed set of frames (contracts/link-protocol.md §3 and §4): one JSON object on one
//! line, decoded strictly and encoded to one line. A defect is one value that repeats nothing of
//! the frame.

use std::fmt;

use serde_json::{Map, Value};

/// The most bytes of a frame, not counting its line feed.
pub const MAX_FRAME_BYTES: usize = 2 * 1024 * 1024;
/// The version both sides state.
pub const VERSION: u64 = 1;
/// The longest time to live, in milliseconds.
pub const MAX_TTL_MS: u64 = 600_000;
/// The longest tool name, in characters.
pub const MAX_TOOL_CHARS: usize = 64;
/// The only value the OS permission state has in this version.
pub const OS_PERMISSION: &str = "not_reported";
/// The MCP revision a device description names.
pub const PROTOCOL: &str = "2026-07-28";

/// The frame is not one of the protocol's. It holds nothing of the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadFrame;

/// A value whose `Debug` prints a fixed word: a code, arguments or a reply.
#[derive(Clone, PartialEq)]
pub struct Opaque<T>(pub T);

impl<T> fmt::Debug for Opaque<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Opaque")
    }
}

/// Why the device or the gateway refused (contracts/link-protocol.md §3 and §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Enrolment only.
    BadCode,
    /// The connection value is not this link's.
    WrongConnection,
    /// The device identifier is not this device's.
    WrongDevice,
    /// The request identifier was seen on this link.
    Replayed,
    /// Too many requests are in flight.
    Busy,
    /// The pairing is gone.
    Retired,
    /// The time ran out on the device.
    Expired,
    /// The device's service could not be reached.
    ServiceUnavailable,
    /// The service's reply was not one.
    ServiceFailure,
    /// This platform has no served path.
    Unsupported,
}

impl Why {
    /// Every reason.
    pub const ALL: [Why; 10] = [
        Self::BadCode,
        Self::WrongConnection,
        Self::WrongDevice,
        Self::Replayed,
        Self::Busy,
        Self::Retired,
        Self::Expired,
        Self::ServiceUnavailable,
        Self::ServiceFailure,
        Self::Unsupported,
    ];

    /// The word on the link.
    pub fn name(self) -> &'static str {
        match self {
            Self::BadCode => "bad_code",
            Self::WrongConnection => "wrong_connection",
            Self::WrongDevice => "wrong_device",
            Self::Replayed => "replayed",
            Self::Busy => "busy",
            Self::Retired => "retired",
            Self::Expired => "expired",
            Self::ServiceUnavailable => "service_unavailable",
            Self::ServiceFailure => "service_failure",
            Self::Unsupported => "unsupported",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|why| why.name() == text)
    }
}

/// What a device says of itself (contracts/link-protocol.md §8). The protocol and the OS
/// permission have one value each, so they are not fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Description {
    /// `<os>-<arch>`.
    pub platform: String,
    /// The tools its service lists, in the reply's order.
    pub tools: Vec<String>,
}

impl Description {
    /// As a JSON value.
    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("platform".into(), self.platform.clone().into());
        map.insert("protocol".into(), PROTOCOL.into());
        map.insert("tools".into(), self.tools.clone().into());
        map.insert("os_permission".into(), OS_PERMISSION.into());
        Value::Object(map)
    }

    fn from_value(value: &Value) -> Result<Self, BadFrame> {
        let mut members = Members::of(value)?;
        let platform = members.text("platform")?.to_owned();
        let protocol = members.text("protocol")?;
        let permission = members.text("os_permission")?;
        let tools = members
            .take("tools")?
            .as_array()
            .ok_or(BadFrame)?
            .iter()
            .map(|tool| tool.as_str().map(str::to_owned).ok_or(BadFrame))
            .collect::<Result<_, _>>()?;
        members.end()?;
        if protocol != PROTOCOL || permission != OS_PERMISSION {
            return Err(BadFrame);
        }
        Ok(Self { platform, tools })
    }
}

/// One frame.
#[derive(Clone, PartialEq)]
pub enum Frame {
    /// Device to gateway, on a connection without a certificate.
    Enrol {
        /// The one-time code.
        code: Opaque<String>,
        /// The device identifier.
        device: String,
        /// The device certificate's DER bytes in standard base64.
        certificate: String,
    },
    /// The answer to `enrol`.
    Enrolled {
        /// `p-<n>`.
        pairing: String,
    },
    /// The device's first frame on a link.
    Hello {
        /// The device identifier.
        device: String,
        /// What the device says of itself.
        description: Description,
    },
    /// The gateway's answer to `hello`.
    Welcome {
        /// The link's connection value.
        connection: String,
        /// `p-<n>`.
        pairing: String,
    },
    /// A tool listing.
    List {
        /// The request identifier.
        id: String,
        /// The link's connection value.
        connection: String,
        /// The target device.
        device: String,
        /// Time to live.
        ttl_ms: u64,
    },
    /// A call of one tool.
    Call {
        /// The request identifier.
        id: String,
        /// The link's connection value.
        connection: String,
        /// The target device.
        device: String,
        /// Time to live.
        ttl_ms: u64,
        /// The tool's name.
        tool: String,
        /// Its arguments, a JSON object.
        arguments: Opaque<Value>,
    },
    /// Stop a request.
    Cancel {
        /// The request identifier.
        id: String,
    },
    /// The pairing is retired; the gateway then closes.
    Retired,
    /// The service's reply to one request.
    Result {
        /// The request identifier.
        id: String,
        /// The link's connection value.
        connection: String,
        /// An object with exactly one member, `result` or `error`.
        reply: Opaque<Value>,
    },
    /// A refusal: of a request if `id` is given, else of an enrolment.
    Refused {
        /// The request identifier.
        id: Option<String>,
        /// The reason.
        why: Why,
    },
}

impl Frame {
    /// The `t` of the frame.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Enrol { .. } => "enrol",
            Self::Enrolled { .. } => "enrolled",
            Self::Hello { .. } => "hello",
            Self::Welcome { .. } => "welcome",
            Self::List { .. } => "list",
            Self::Call { .. } => "call",
            Self::Cancel { .. } => "cancel",
            Self::Retired => "retired",
            Self::Result { .. } => "result",
            Self::Refused { .. } => "refused",
        }
    }

    /// One line, without its line feed. JSON text holds no line feed of its own.
    pub fn encode(&self) -> String {
        let mut map = Map::new();
        let mut put = |key: &str, value: Value| {
            map.insert(key.to_owned(), value);
        };
        put("t", self.kind().into());
        match self {
            Self::Enrol {
                code,
                device,
                certificate,
            } => {
                put("v", VERSION.into());
                put("code", code.0.clone().into());
                put("device", device.clone().into());
                put("certificate", certificate.clone().into());
            }
            Self::Enrolled { pairing } => put("pairing", pairing.clone().into()),
            Self::Hello {
                device,
                description,
            } => {
                put("v", VERSION.into());
                put("device", device.clone().into());
                put("description", description.to_value());
            }
            Self::Welcome {
                connection,
                pairing,
            } => {
                put("v", VERSION.into());
                put("connection", connection.clone().into());
                put("pairing", pairing.clone().into());
            }
            Self::List {
                id,
                connection,
                device,
                ttl_ms,
            } => {
                put("id", id.clone().into());
                put("connection", connection.clone().into());
                put("device", device.clone().into());
                put("ttl_ms", (*ttl_ms).into());
            }
            Self::Call {
                id,
                connection,
                device,
                ttl_ms,
                tool,
                arguments,
            } => {
                put("id", id.clone().into());
                put("connection", connection.clone().into());
                put("device", device.clone().into());
                put("ttl_ms", (*ttl_ms).into());
                put("tool", tool.clone().into());
                put("arguments", arguments.0.clone());
            }
            Self::Cancel { id } => put("id", id.clone().into()),
            Self::Retired => {}
            Self::Result {
                id,
                connection,
                reply,
            } => {
                put("id", id.clone().into());
                put("connection", connection.clone().into());
                put("reply", reply.0.clone());
            }
            Self::Refused { id, why } => {
                if let Some(id) = id {
                    put("id", id.clone().into());
                }
                put("why", why.name().into());
            }
        }
        Value::Object(map).to_string()
    }

    /// Decodes one line without its line feed. Unknown, missing, extra and wrongly typed
    /// members are all [`BadFrame`].
    pub fn decode(line: &[u8]) -> Result<Self, BadFrame> {
        if line.len() > MAX_FRAME_BYTES || line.contains(&b'\n') {
            return Err(BadFrame);
        }
        let value: Value = serde_json::from_slice(line).map_err(|_| BadFrame)?;
        let mut m = Members::of(&value)?;
        let frame = match m.text("t")? {
            "enrol" => {
                m.version()?;
                Self::Enrol {
                    code: Opaque(m.hex("code", 32)?),
                    device: m.device()?,
                    certificate: m.text("certificate")?.to_owned(),
                }
            }
            "enrolled" => Self::Enrolled {
                pairing: m.pairing()?,
            },
            "hello" => {
                m.version()?;
                Self::Hello {
                    device: m.device()?,
                    description: Description::from_value(m.take("description")?)?,
                }
            }
            "welcome" => {
                m.version()?;
                Self::Welcome {
                    connection: m.hex("connection", 32)?,
                    pairing: m.pairing()?,
                }
            }
            "list" => Self::List {
                id: m.hex("id", 32)?,
                connection: m.hex("connection", 32)?,
                device: m.device()?,
                ttl_ms: m.ttl()?,
            },
            "call" => Self::Call {
                id: m.hex("id", 32)?,
                connection: m.hex("connection", 32)?,
                device: m.device()?,
                ttl_ms: m.ttl()?,
                tool: m.tool()?,
                arguments: Opaque(m.object("arguments")?),
            },
            "cancel" => Self::Cancel {
                id: m.hex("id", 32)?,
            },
            "retired" => Self::Retired,
            "result" => {
                let id = m.hex("id", 32)?;
                let connection = m.hex("connection", 32)?;
                let reply = m.object("reply")?;
                let members = reply.as_object().ok_or(BadFrame)?;
                if members.len() != 1
                    || !(members.contains_key("result") || members.contains_key("error"))
                {
                    return Err(BadFrame);
                }
                Self::Result {
                    id,
                    connection,
                    reply: Opaque(reply),
                }
            }
            "refused" => {
                let id = if m.has("id") {
                    Some(m.hex("id", 32)?)
                } else {
                    None
                };
                let why = Why::parse(m.text("why")?).ok_or(BadFrame)?;
                if id.is_none() != (why == Why::BadCode) {
                    return Err(BadFrame);
                }
                Self::Refused { id, why }
            }
            _ => return Err(BadFrame),
        };
        m.end()?;
        Ok(frame)
    }
}

impl fmt::Debug for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Frame({})", self.kind())
    }
}

/// A device identifier: 1 to 64 of `a-z`, `0-9` and `-`, no hyphen first or last.
pub fn is_device_id(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !text.starts_with('-')
        && !text.ends_with('-')
}

/// `length` lowercase hexadecimal characters.
pub fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `p-<n>`, `n` from 1 with no leading zero.
pub fn is_pairing_id(text: &str) -> bool {
    text.strip_prefix("p-").is_some_and(|n| {
        (1..=9).contains(&n.len()) && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit())
    })
}

/// The members of an object, each of which must be read exactly once.
struct Members<'v> {
    map: &'v Map<String, Value>,
    read: usize,
}

impl<'v> Members<'v> {
    fn of(value: &'v Value) -> Result<Self, BadFrame> {
        Ok(Self {
            map: value.as_object().ok_or(BadFrame)?,
            read: 0,
        })
    }

    fn has(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }

    fn take(&mut self, key: &str) -> Result<&'v Value, BadFrame> {
        let value = self.map.get(key).ok_or(BadFrame)?;
        self.read += 1;
        Ok(value)
    }

    fn end(self) -> Result<(), BadFrame> {
        if self.read == self.map.len() {
            Ok(())
        } else {
            Err(BadFrame)
        }
    }

    fn text(&mut self, key: &str) -> Result<&'v str, BadFrame> {
        self.take(key)?.as_str().ok_or(BadFrame)
    }

    fn version(&mut self) -> Result<(), BadFrame> {
        match self.take("v")?.as_u64() {
            Some(VERSION) => Ok(()),
            _ => Err(BadFrame),
        }
    }

    fn hex(&mut self, key: &str, length: usize) -> Result<String, BadFrame> {
        let text = self.text(key)?;
        is_hex(text, length)
            .then(|| text.to_owned())
            .ok_or(BadFrame)
    }

    fn device(&mut self) -> Result<String, BadFrame> {
        let text = self.text("device")?;
        is_device_id(text).then(|| text.to_owned()).ok_or(BadFrame)
    }

    fn pairing(&mut self) -> Result<String, BadFrame> {
        let text = self.text("pairing")?;
        is_pairing_id(text).then(|| text.to_owned()).ok_or(BadFrame)
    }

    fn ttl(&mut self) -> Result<u64, BadFrame> {
        self.take("ttl_ms")?
            .as_u64()
            .filter(|ttl| (1..=MAX_TTL_MS).contains(ttl))
            .ok_or(BadFrame)
    }

    fn tool(&mut self) -> Result<String, BadFrame> {
        let text = self.text("tool")?;
        (1..=MAX_TOOL_CHARS)
            .contains(&text.chars().count())
            .then(|| text.to_owned())
            .ok_or(BadFrame)
    }

    fn object(&mut self, key: &str) -> Result<Value, BadFrame> {
        let value = self.take(key)?;
        value.is_object().then(|| value.clone()).ok_or(BadFrame)
    }
}

/// RS08 (every platform).
#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{
        BadFrame, Description, Frame, MAX_FRAME_BYTES, Opaque, Why, is_device_id, is_pairing_id,
    };

    const ID: &str = "0123456789abcdef0123456789abcdef";

    fn id() -> String {
        ID.to_owned()
    }

    fn every_frame() -> Vec<Frame> {
        let mut frames = vec![
            Frame::Enrol {
                code: Opaque(id()),
                device: "d-1".into(),
                certificate: "AAAA".into(),
            },
            Frame::Enrolled {
                pairing: "p-1".into(),
            },
            Frame::Hello {
                device: "demo-device".into(),
                description: Description {
                    platform: "linux-x86_64".into(),
                    tools: vec!["mail.search".into()],
                },
            },
            Frame::Welcome {
                connection: id(),
                pairing: "p-12".into(),
            },
            Frame::List {
                id: id(),
                connection: id(),
                device: "d".into(),
                ttl_ms: 1,
            },
            Frame::Call {
                id: id(),
                connection: id(),
                device: "d".into(),
                ttl_ms: 600_000,
                tool: "mail.read".into(),
                arguments: Opaque(json!({ "mailbox": "a\nb", "id": "x" })),
            },
            Frame::Cancel { id: id() },
            Frame::Retired,
            Frame::Result {
                id: id(),
                connection: id(),
                reply: Opaque(json!({ "result": { "n": 1 } })),
            },
            Frame::Result {
                id: id(),
                connection: id(),
                reply: Opaque(json!({ "error": { "code": -32602, "message": "x" } })),
            },
            Frame::Refused {
                id: None,
                why: Why::BadCode,
            },
        ];
        frames.extend(
            Why::ALL
                .into_iter()
                .filter(|w| *w != Why::BadCode)
                .map(|why| Frame::Refused {
                    id: Some(id()),
                    why,
                }),
        );
        frames
    }

    #[test]
    fn every_frame_is_one_line_and_reads_back() {
        for frame in every_frame() {
            let line = frame.encode();
            assert!(!line.contains('\n'), "{frame:?}");
            assert!(
                Frame::decode(line.as_bytes()) == Ok(frame.clone()),
                "{frame:?}"
            );
        }
    }

    #[test]
    fn a_debug_print_holds_nothing_of_the_frame() {
        for frame in every_frame() {
            let printed = format!("{frame:?}");
            assert!(
                !printed.contains(ID) && !printed.contains("mail"),
                "{printed}"
            );
        }
        assert_eq!(format!("{:?}", Opaque("secret")), "Opaque");
    }

    fn rejects(value: &Value) {
        assert!(
            Frame::decode(value.to_string().as_bytes()) == Err(BadFrame),
            "{value}"
        );
    }

    #[test]
    fn every_extra_missing_and_wrongly_typed_member_is_rejected() {
        for frame in every_frame() {
            let good: Value = serde_json::from_str(&frame.encode()).expect("JSON");
            let mut extra = good.clone();
            extra["zzz"] = json!(1);
            rejects(&extra);
            for key in good.as_object().expect("object").keys() {
                let mut missing = good.clone();
                missing.as_object_mut().expect("object").remove(key);
                // Without its `id` a refusal with another reason is an enrolment's, and refused.
                rejects(&missing);
                for wrong in [json!(null), json!(true), json!([1])] {
                    let mut typed = good.clone();
                    typed[key] = wrong;
                    rejects(&typed);
                }
            }
        }
    }

    #[test]
    fn each_defect_is_rejected() {
        let call = json!({ "t": "call", "id": ID, "connection": ID, "device": "d",
            "ttl_ms": 5, "tool": "x", "arguments": {} });
        assert!(Frame::decode(call.to_string().as_bytes()).is_ok());
        let change = |key: &str, value: Value| {
            let mut changed = call.clone();
            changed[key] = value;
            rejects(&changed);
        };
        change("t", json!("approve"));
        for ttl in [json!(0), json!(600_001), json!("5"), json!(-1), json!(1.5)] {
            change("ttl_ms", ttl);
        }
        for bad in ["", "ab", &"g".repeat(32), &"A".repeat(32), &"a".repeat(33)] {
            change("id", json!(bad));
            change("connection", json!(bad));
        }
        for bad in ["", "-d", "d-", "D", "d_1", &"d".repeat(65)] {
            change("device", json!(bad));
        }
        change("tool", json!(""));
        change("tool", json!("x".repeat(65)));
        change("arguments", json!("x"));
        let result = |reply: Value| {
            rejects(&json!({ "t": "result", "id": ID, "connection": ID, "reply": reply }));
        };
        result(json!({}));
        result(json!({ "result": 1, "error": 2 }));
        result(json!({ "other": 1 }));
        rejects(&json!({ "t": "refused", "why": "busy" }));
        rejects(&json!({ "t": "refused", "id": ID, "why": "bad_code" }));
        rejects(&json!({ "t": "hello", "v": 2, "device": "d",
            "description": { "platform": "p", "protocol": "2026-07-28",
                "tools": [], "os_permission": "not_reported" } }));
        rejects(&json!([1]));
        assert!(Frame::decode(b"not json") == Err(BadFrame));
        assert!(Frame::decode(b"") == Err(BadFrame));
        assert!(Frame::decode(b"{\"t\":\"retired\"}\n") == Err(BadFrame));
    }

    #[test]
    fn the_bound_holds_at_its_edges() {
        let frame = |padding: usize| {
            format!(
                "{{\"t\":\"call\",\"id\":\"{ID}\",\"connection\":\"{ID}\",\"device\":\"d\",\
                 \"ttl_ms\":1,\"tool\":\"x\",\"arguments\":{{\"a\":\"{}\"}}}}",
                "a".repeat(padding)
            )
        };
        let base = frame(0).len();
        let at = frame(MAX_FRAME_BYTES - base);
        assert_eq!(at.len(), MAX_FRAME_BYTES);
        assert!(Frame::decode(at.as_bytes()).is_ok());
        assert!(Frame::decode(frame(MAX_FRAME_BYTES - base + 1).as_bytes()) == Err(BadFrame));
    }

    #[test]
    fn no_prefix_or_single_byte_change_panics() {
        for frame in every_frame() {
            let line = frame.encode().into_bytes();
            for end in 0..line.len() {
                let _ = Frame::decode(&line[..end]);
            }
            for at in 0..line.len() {
                for byte in [0_u8, b'"', b'}', b'{', b'9', 0xff, b'\n'] {
                    let mut changed = line.clone();
                    changed[at] = byte;
                    let _ = Frame::decode(&changed);
                }
            }
        }
    }

    #[test]
    fn identifier_grammars() {
        assert!(is_device_id("a") && is_device_id(&"a".repeat(64)) && is_device_id("a-1-b"));
        assert!(is_pairing_id("p-1") && is_pairing_id("p-120"));
        for bad in ["p-0", "p-01", "p-", "q-1", "p-1234567890"] {
            assert!(!is_pairing_id(bad), "{bad}");
        }
    }
}
