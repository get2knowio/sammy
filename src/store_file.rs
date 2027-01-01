//! Reads the text of a synthetic mail store document (the format of
//! `fixtures/mail/store.json`) into a [`MemoryStore`]. It takes text: nothing here opens a
//! file. Its errors name a defect and a position and repeat no text of the document.

use std::collections::HashSet;
use std::error::Error;
use std::fmt;

use sammy_core::{MessageId, MessageSummary, ReceivedAt, Sender};
use sammy_mail_memory::{MemoryStore, StoreError, StoredMessage};
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

/// The longest document read, in bytes.
pub const MAX_BYTES: usize = 1 << 20;

/// The most marks one message carries, and the longest mark in characters.
const MAX_MARKS: usize = 16;
const MAX_MARK: usize = 256;

/// What is wrong with the text, and where.
#[derive(Clone, PartialEq, Eq)]
pub struct StoreFileError {
    /// The defect.
    pub defect: StoreDefect,
    /// Where it is.
    pub at: Position,
}

/// Every way the text can be wrong, in the order the checks are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreDefect {
    /// The text is longer than 1 MiB.
    TooLarge,
    /// The text is not one JSON value.
    NotWellFormed,
    /// A member or the document has the wrong JSON type.
    WrongType,
    /// An object repeats a key.
    DuplicateKey,
    /// An object has a key the format does not define.
    UnknownField,
    /// A defined member is absent.
    MissingField,
    /// `schema` is a whole number other than 1.
    UnsupportedSchema,
    /// An `id` is not a message identifier.
    BadMessageId,
    /// A `received_at` is not a time.
    BadReceivedAt,
    /// A mailbox is listed twice, a message lies outside the listed mailboxes, or two
    /// messages share an identifier.
    Inconsistent,
    /// A message's `marks` has more than 16 entries, or one that is empty, longer than 256
    /// characters, with a control character or repeated. Checked with each message.
    BadMarks,
}

/// Where a defect is.
#[derive(Clone, PartialEq, Eq)]
pub enum Position {
    /// The text as a whole.
    Whole,
    /// A place in the text, from the parser.
    Text {
        /// Line, from 1.
        line: usize,
        /// Column.
        column: usize,
    },
    /// A JSON pointer built only from the format's own member names and list indexes.
    Path(String),
}

impl fmt::Display for StoreDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "too_large",
            Self::NotWellFormed => "not_well_formed",
            Self::WrongType => "wrong_type",
            Self::DuplicateKey => "duplicate_key",
            Self::UnknownField => "unknown_field",
            Self::MissingField => "missing_field",
            Self::UnsupportedSchema => "unsupported_schema",
            Self::BadMessageId => "bad_message_id",
            Self::BadReceivedAt => "bad_received_at",
            Self::Inconsistent => "inconsistent",
            Self::BadMarks => "bad_marks",
        })
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Whole => f.write_str("the whole text"),
            Self::Text { line, column } => write!(f, "line {line}, column {column}"),
            Self::Path(path) if path.is_empty() => f.write_str("the document"),
            Self::Path(path) => f.write_str(path),
        }
    }
}

impl fmt::Debug for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for StoreFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.defect, self.at)
    }
}

impl fmt::Debug for StoreFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for StoreFileError {}

/// A JSON value that keeps every member of an object, repeated keys included. It holds text
/// of the document, so it prints nothing.
pub(crate) enum Node {
    /// `null`.
    Null,
    Flag,
    /// A non-negative whole number.
    Whole(u64),
    /// Any other number.
    Number,
    Text(String),
    List(Vec<Node>),
    Object(Vec<(String, Node)>),
}

struct NodeVisitor;

impl<'de> Visitor<'de> for NodeVisitor {
    type Value = Node;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_bool<E>(self, _: bool) -> Result<Node, E> {
        Ok(Node::Flag)
    }

    fn visit_i64<E>(self, value: i64) -> Result<Node, E> {
        Ok(u64::try_from(value).map_or(Node::Number, Node::Whole))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Node, E> {
        Ok(Node::Whole(value))
    }

    fn visit_f64<E>(self, _: f64) -> Result<Node, E> {
        Ok(Node::Number)
    }

    fn visit_str<E>(self, value: &str) -> Result<Node, E> {
        Ok(Node::Text(value.to_owned()))
    }

    fn visit_unit<E>(self) -> Result<Node, E> {
        Ok(Node::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Node, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = list.next_element()? {
            items.push(item);
        }
        Ok(Node::List(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<Node, A::Error> {
        let mut members = Vec::new();
        while let Some(member) = object.next_entry()? {
            members.push(member);
        }
        Ok(Node::Object(members))
    }
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(NodeVisitor)
    }
}

pub(crate) fn fail(defect: StoreDefect, path: &str) -> StoreFileError {
    StoreFileError {
        defect,
        at: Position::Path(path.to_owned()),
    }
}

/// An object whose keys are all different and all defined by the format.
pub(crate) struct Object<'a> {
    members: &'a [(String, Node)],
    path: &'a str,
}

impl<'a> Object<'a> {
    pub(crate) fn new(
        node: &'a Node,
        path: &'a str,
        defined: &[&str],
    ) -> Result<Self, StoreFileError> {
        let Node::Object(members) = node else {
            return Err(fail(StoreDefect::WrongType, path));
        };
        let mut seen = HashSet::new();
        if !members.iter().all(|(key, _)| seen.insert(key.as_str())) {
            return Err(fail(StoreDefect::DuplicateKey, path));
        }
        if !members
            .iter()
            .all(|(key, _)| defined.contains(&key.as_str()))
        {
            return Err(fail(StoreDefect::UnknownField, path));
        }
        Ok(Self { members, path })
    }

    pub(crate) fn path_of(&self, name: &str) -> String {
        format!("{}/{name}", self.path)
    }

    fn optional(&self, name: &str) -> Option<&'a Node> {
        self.members
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    pub(crate) fn required(&self, name: &str) -> Result<&'a Node, StoreFileError> {
        self.optional(name)
            .ok_or_else(|| fail(StoreDefect::MissingField, &self.path_of(name)))
    }

    pub(crate) fn text(&self, name: &str) -> Result<String, StoreFileError> {
        text_of(self.required(name)?, &self.path_of(name))
    }

    fn text_or_null(&self, name: &str) -> Result<Option<String>, StoreFileError> {
        match self.required(name)? {
            Node::Null => Ok(None),
            node => text_of(node, &self.path_of(name)).map(Some),
        }
    }

    fn flag(&self, name: &str) -> Result<(), StoreFileError> {
        match self.required(name)? {
            Node::Flag => Ok(()),
            _ => Err(fail(StoreDefect::WrongType, &self.path_of(name))),
        }
    }
}

pub(crate) fn text_of(node: &Node, path: &str) -> Result<String, StoreFileError> {
    match node {
        Node::Text(text) => Ok(text.clone()),
        _ => Err(fail(StoreDefect::WrongType, path)),
    }
}

/// Reads each item of a list with its path.
pub(crate) fn list_of<T>(
    node: &Node,
    path: &str,
    mut read: impl FnMut(&Node, &str) -> Result<T, StoreFileError>,
) -> Result<Vec<T>, StoreFileError> {
    let Node::List(items) = node else {
        return Err(fail(StoreDefect::WrongType, path));
    };
    items
        .iter()
        .enumerate()
        .map(|(index, item)| read(item, &format!("{path}/{index}")))
        .collect()
}

/// An account's key and its mailbox names.
fn account(node: &Node, path: &str) -> Result<(String, Vec<String>), StoreFileError> {
    let object = Object::new(node, path, &["key", "address", "mailboxes"])?;
    let key = object.text("key")?;
    object.text("address")?;
    let mailboxes = list_of(
        object.required("mailboxes")?,
        &object.path_of("mailboxes"),
        text_of,
    )?;
    Ok((key, mailboxes))
}

/// The owner's bindings live in the policy: an alias is checked for shape and dropped.
fn alias(node: &Node, path: &str) -> Result<(), StoreFileError> {
    let object = Object::new(node, path, &["alias", "account", "mailbox"])?;
    for name in ["alias", "account", "mailbox"] {
        object.text(name)?;
    }
    Ok(())
}

fn message(node: &Node, path: &str) -> Result<StoredMessage, StoreFileError> {
    let object = Object::new(
        node,
        path,
        &[
            "id",
            "account",
            "mailbox",
            "sender",
            "subject",
            "received_at",
            "unread",
            "role",
            "marks",
        ],
    )?;
    let id = object.text("id")?;
    let id = MessageId::parse(&id)
        .ok_or_else(|| fail(StoreDefect::BadMessageId, &object.path_of("id")))?;
    let account = object.text("account")?;
    let mailbox = object.text("mailbox")?;
    let sender_path = object.path_of("sender");
    let sender = Object::new(
        object.required("sender")?,
        &sender_path,
        &["name", "address"],
    )?;
    let sender = Sender::new(
        sender.text_or_null("name")?,
        sender.text_or_null("address")?,
    );
    let subject = object.text("subject")?;
    let received_at = object.text("received_at")?;
    let received_at = ReceivedAt::parse(&received_at)
        .ok_or_else(|| fail(StoreDefect::BadReceivedAt, &object.path_of("received_at")))?;
    object.flag("unread")?;
    object.text("role")?;
    let marks = match object.optional("marks") {
        Some(node) => marks(node, &object.path_of("marks"))?,
        None => Vec::new(),
    };
    let summary = MessageSummary::new(id, sender, subject, received_at);
    Ok(StoredMessage::new(account, mailbox, summary).marked(marks))
}

/// The optional `marks` of a message (spec 015).
fn marks(node: &Node, path: &str) -> Result<Vec<String>, StoreFileError> {
    let marks = list_of(node, path, text_of)?;
    if marks.len() > MAX_MARKS {
        return Err(fail(StoreDefect::BadMarks, path));
    }
    let mut seen = HashSet::new();
    for (index, mark) in marks.iter().enumerate() {
        let bounded = (1..=MAX_MARK).contains(&mark.chars().count());
        if !bounded || mark.chars().any(char::is_control) || !seen.insert(mark.as_str()) {
            return Err(fail(StoreDefect::BadMarks, &format!("{path}/{index}")));
        }
    }
    Ok(marks)
}

/// The text as a tree, if it is one JSON value and no longer than the bound.
pub(crate) fn parse(text: &str) -> Result<Node, StoreFileError> {
    if text.len() > MAX_BYTES {
        return Err(StoreFileError {
            defect: StoreDefect::TooLarge,
            at: Position::Whole,
        });
    }
    // The parser's message can quote the text, so only its position is kept.
    serde_json::from_str(text).map_err(|error| StoreFileError {
        defect: StoreDefect::NotWellFormed,
        at: Position::Text {
            line: error.line(),
            column: error.column(),
        },
    })
}

/// Reads and checks a store document. The first failure is the error and nothing is loaded.
pub fn load(text: &str) -> Result<MemoryStore, StoreFileError> {
    let tree = parse(text)?;
    let document = Object::new(&tree, "", &["schema", "accounts", "aliases", "messages"])?;
    match document.required("schema")? {
        Node::Whole(1) => {}
        Node::Whole(_) => return Err(fail(StoreDefect::UnsupportedSchema, "/schema")),
        _ => return Err(fail(StoreDefect::WrongType, "/schema")),
    }
    let accounts = list_of(document.required("accounts")?, "/accounts", account)?;
    list_of(document.required("aliases")?, "/aliases", alias)?;
    let messages = list_of(document.required("messages")?, "/messages", message)?;

    // Where each pair was written, for a refusal of the pair.
    let mut pairs = Vec::new();
    let mut paths = Vec::new();
    for (index, (key, mailboxes)) in accounts.into_iter().enumerate() {
        for (position, mailbox) in mailboxes.into_iter().enumerate() {
            pairs.push((key.clone(), mailbox));
            paths.push(format!("/accounts/{index}/mailboxes/{position}"));
        }
    }
    MemoryStore::new(pairs, messages).map_err(|error| {
        let path = match error {
            StoreError::RepeatedMailbox { index } => paths.get(index).cloned().unwrap_or_default(),
            StoreError::MessageOutsideMailboxes { index }
            | StoreError::RepeatedMessageId { index } => format!("/messages/{index}"),
            // A store document holds no body.
            StoreError::BodyWithoutMessage { .. } | StoreError::RepeatedBody { .. } => {
                String::new()
            }
        };
        fail(StoreDefect::Inconsistent, &path)
    })
}
