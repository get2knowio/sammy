//! Reads the text of an owner's policy document.

use std::collections::HashSet;
use std::error::Error;
use std::fmt;

use sammy_core::{BindingDraft, OwnerScopeDraft, Policy, PolicyDraft, PolicyError, RuleDraft};
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

/// The longest document read, in bytes.
pub const MAX_BYTES: usize = 1 << 20;

/// What is wrong with the text, and where. It repeats nothing the document contains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileError {
    /// The defect.
    pub defect: FileDefect,
    /// Where it is.
    pub at: Position,
}

/// Every way the text can be wrong as a policy document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileDefect {
    /// The text is longer than 1 MiB.
    TooLarge,
    /// The text is not one JSON value.
    NotWellFormed,
    /// An object repeats a key.
    DuplicateKey,
    /// An object has a key the format does not define.
    UnknownField,
    /// A required member is absent.
    MissingField,
    /// A member has the wrong JSON type, or the document is not an object.
    WrongType,
    /// `schema` is a whole number other than 1.
    UnsupportedSchema,
}

/// Where a defect is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Position {
    /// A place in the text, from the parser.
    Text {
        /// Line, from 1.
        line: usize,
        /// Column.
        column: usize,
    },
    /// A JSON pointer built only from the format's own member names and list indexes.
    Path(String),
    /// The text as a whole.
    Whole,
}

impl fmt::Display for FileDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "too_large",
            Self::NotWellFormed => "not_well_formed",
            Self::DuplicateKey => "duplicate_key",
            Self::UnknownField => "unknown_field",
            Self::MissingField => "missing_field",
            Self::WrongType => "wrong_type",
            Self::UnsupportedSchema => "unsupported_schema",
        })
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text { line, column } => write!(f, "line {line}, column {column}"),
            Self::Path(path) if path.is_empty() => f.write_str("the document"),
            Self::Path(path) => f.write_str(path),
            Self::Whole => f.write_str("the whole text"),
        }
    }
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid policy document: {} at {}", self.defect, self.at)
    }
}

impl Error for FileError {}

/// Why a document did not become a policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    /// The text is not a policy document.
    File(FileError),
    /// The document describes an invalid policy.
    Policy(PolicyError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::Policy(error) => error.fmt(f),
        }
    }
}

impl Error for LoadError {}

/// Reads the text into an unchecked draft.
///
/// The checks are made in this order and the first failure is returned: the size; that the
/// text is one JSON value; then the document depth first, and within each object a repeated
/// key, an unknown field, and the defined members in the order the format lists them.
pub fn parse(text: &str) -> Result<PolicyDraft, FileError> {
    if text.len() > MAX_BYTES {
        return Err(FileError {
            defect: FileDefect::TooLarge,
            at: Position::Whole,
        });
    }
    // The parser's message can quote the text, so only its position is kept.
    let tree: Node = serde_json::from_str(text).map_err(|error| FileError {
        defect: FileDefect::NotWellFormed,
        at: Position::Text {
            line: error.line(),
            column: error.column(),
        },
    })?;
    draft(&tree)
}

/// Reads and checks a policy document. It takes text: nothing here opens a file.
pub fn load(text: &str) -> Result<Policy, LoadError> {
    let draft = parse(text).map_err(LoadError::File)?;
    Policy::new(draft).map_err(LoadError::Policy)
}

/// A JSON value that keeps every member of an object, repeated keys included. Its depth is
/// bounded by the parser's recursion limit.
pub(crate) enum Node {
    /// `null`, a boolean, or a number that is not a non-negative whole number.
    Other,
    Whole(u64),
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
        Ok(Node::Other)
    }

    fn visit_i64<E>(self, value: i64) -> Result<Node, E> {
        Ok(u64::try_from(value).map_or(Node::Other, Node::Whole))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Node, E> {
        Ok(Node::Whole(value))
    }

    fn visit_f64<E>(self, _: f64) -> Result<Node, E> {
        Ok(Node::Other)
    }

    fn visit_str<E>(self, value: &str) -> Result<Node, E> {
        Ok(Node::Text(value.to_owned()))
    }

    fn visit_unit<E>(self) -> Result<Node, E> {
        Ok(Node::Other)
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

fn fail(defect: FileDefect, path: &str) -> FileError {
    FileError {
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
    pub(crate) fn new(node: &'a Node, path: &'a str, defined: &[&str]) -> Result<Self, FileError> {
        let Node::Object(members) = node else {
            return Err(fail(FileDefect::WrongType, path));
        };
        let mut seen = HashSet::new();
        if !members.iter().all(|(key, _)| seen.insert(key.as_str())) {
            return Err(fail(FileDefect::DuplicateKey, path));
        }
        if !members
            .iter()
            .all(|(key, _)| defined.contains(&key.as_str()))
        {
            return Err(fail(FileDefect::UnknownField, path));
        }
        Ok(Self { members, path })
    }

    fn path_of(&self, name: &str) -> String {
        format!("{}/{name}", self.path)
    }

    pub(crate) fn optional(&self, name: &str) -> Option<&'a Node> {
        self.members
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    pub(crate) fn required(&self, name: &str) -> Result<&'a Node, FileError> {
        self.optional(name)
            .ok_or_else(|| fail(FileDefect::MissingField, &self.path_of(name)))
    }

    pub(crate) fn text(&self, name: &str) -> Result<String, FileError> {
        text_of(self.required(name)?, &self.path_of(name))
    }

    pub(crate) fn whole(&self, name: &str) -> Result<u64, FileError> {
        match self.required(name)? {
            Node::Whole(value) => Ok(*value),
            _ => Err(fail(FileDefect::WrongType, &self.path_of(name))),
        }
    }
}

fn text_of(node: &Node, path: &str) -> Result<String, FileError> {
    match node {
        Node::Text(text) => Ok(text.clone()),
        _ => Err(fail(FileDefect::WrongType, path)),
    }
}

/// Reads each item of a list with its path.
pub(crate) fn list_of<T>(
    node: &Node,
    path: &str,
    read: impl Fn(&Node, &str) -> Result<T, FileError>,
) -> Result<Vec<T>, FileError> {
    let Node::List(items) = node else {
        return Err(fail(FileDefect::WrongType, path));
    };
    items
        .iter()
        .enumerate()
        .map(|(index, item)| read(item, &format!("{path}/{index}")))
        .collect()
}

fn draft(tree: &Node) -> Result<PolicyDraft, FileError> {
    let document = Object::new(
        tree,
        "",
        &[
            "schema",
            "revision",
            "profile",
            "owner_scope",
            "mailboxes",
            "rules",
            "remote",
        ],
    )?;
    if document.whole("schema")? != 1 {
        return Err(fail(FileDefect::UnsupportedSchema, "/schema"));
    }
    Ok(PolicyDraft {
        revision: document.whole("revision")?,
        profile: document.text("profile")?,
        bindings: list_of(document.required("mailboxes")?, "/mailboxes", binding)?,
        rules: list_of(document.required("rules")?, "/rules", rule)?,
        remote_rules: match document.optional("remote") {
            Some(node) => remote_rules(node)?,
            None => Vec::new(),
        },
        owner_scope: document
            .optional("owner_scope")
            .map(owner_scope)
            .transpose()?,
    })
}

/// The optional `owner_scope` member (spec 015). Its words are checked by the core.
fn owner_scope(node: &Node) -> Result<OwnerScopeDraft, FileError> {
    let object = Object::new(node, "/owner_scope", &["kind", "marker"])?;
    Ok(OwnerScopeDraft {
        kind: object.text("kind")?,
        marker: object.text("marker")?,
    })
}

/// The rules of the optional `remote` member: the only rules that decide for a remote caller.
fn remote_rules(node: &Node) -> Result<Vec<RuleDraft>, FileError> {
    let remote = Object::new(node, "/remote", &["rules"])?;
    list_of(remote.required("rules")?, "/remote/rules", rule)
}

fn binding(node: &Node, path: &str) -> Result<BindingDraft, FileError> {
    let object = Object::new(node, path, &["alias", "account", "mailbox"])?;
    Ok(BindingDraft {
        alias: object.text("alias")?,
        account: object.text("account")?,
        mailbox: object.text("mailbox")?,
    })
}

fn rule(node: &Node, path: &str) -> Result<RuleDraft, FileError> {
    let object = Object::new(
        node,
        path,
        &["id", "operation", "effect", "mailboxes", "note"],
    )?;
    Ok(RuleDraft {
        id: object.text("id")?,
        operation: object.text("operation")?,
        effect: object.text("effect")?,
        mailboxes: object
            .optional("mailboxes")
            .map(|node| list_of(node, &object.path_of("mailboxes"), text_of))
            .transpose()?,
        note: object
            .optional("note")
            .map(|node| text_of(node, &object.path_of("note")))
            .transpose()?,
    })
}
