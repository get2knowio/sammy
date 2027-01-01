//! `mail.search` as decision 02 defines it, and `mail.read` as
//! `specs/006-approvals-revocation-audit/contracts/mail-read.md` does: raw arguments, their
//! validation, the validated requests, the typed results, the closed provider errors and the
//! provider interface.
//!
//! No type here that can hold caller-supplied or provider-supplied text prints it.

use std::collections::BTreeMap;
use std::fmt;

use crate::engine::{Authorized, ForOwner};
use crate::grammar::is_name;
use crate::operation::Operation;
use crate::scope::{ItemCount, MarkerKind, Observed};

/// One argument value as the transport adapter received it.
#[derive(Clone, PartialEq)]
pub enum RawValue {
    /// A string.
    Text(String),
    /// A number.
    Number(f64),
    /// Null, a boolean, a list or an object.
    Other,
}

impl fmt::Debug for RawValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RawValue(<redacted>)")
    }
}

/// What a caller sent, one value per key, not validated.
#[derive(Clone)]
pub struct RawArguments {
    entries: BTreeMap<String, RawValue>,
}

impl RawArguments {
    /// No argument.
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    /// Returns true if the key was already present; the new value replaces the old.
    pub fn insert(&mut self, key: String, value: RawValue) -> bool {
        self.entries.insert(key, value).is_some()
    }

    /// The number of keys.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there is no argument.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl fmt::Debug for RawArguments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RawArguments(<redacted>)")
    }
}

/// A mailbox alias with a valid syntax. It says nothing about whether the alias is declared or
/// granted.
///
/// Printing it gives a placeholder, because the same type carries what a caller sent.
#[derive(Clone, PartialEq, Eq)]
pub struct MailboxAlias(String);

impl MailboxAlias {
    /// 1 to 32 characters from `a`-`z`, `0`-`9` and `-`, not beginning or ending with `-`.
    pub fn parse(text: &str) -> Option<Self> {
        is_name(text, 32).then(|| Self(text.to_owned()))
    }

    /// The alias.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for MailboxAlias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MailboxAlias(<redacted>)")
    }
}

/// A subject substring within the contract's bounds.
#[derive(Clone, PartialEq, Eq)]
pub struct SubjectNeedle(String);

impl SubjectNeedle {
    /// 1 to 256 characters with no control character. Spaces are kept.
    pub fn parse(text: &str) -> Option<Self> {
        ((1..=256).contains(&text.chars().count()) && !text.chars().any(char::is_control))
            .then(|| Self(text.to_owned()))
    }

    /// The substring.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SubjectNeedle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SubjectNeedle(<redacted>)")
    }
}

/// A result limit from 1 to 5. Never clamped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit(u8);

impl Limit {
    /// The largest limit.
    pub const MAX: u8 = 5;

    /// `None` outside 1 to 5.
    pub fn new(value: u8) -> Option<Self> {
        (1..=Self::MAX).contains(&value).then_some(Self(value))
    }

    /// A whole number from 1 to 5, judged by value, so that `5.0` is 5.
    pub fn from_number(value: f64) -> Option<Self> {
        (1..=Self::MAX).find(|n| f64::from(*n) == value).map(Self)
    }

    /// The limit.
    pub fn get(self) -> u8 {
        self.0
    }
}

/// The one argument an invalid request names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// A key the contract does not define.
    UnknownField,
    /// `mailbox`.
    Mailbox,
    /// `subject_contains`.
    SubjectContains,
    /// `limit`.
    Limit,
    /// `id`.
    Id,
}

impl Field {
    /// The name used in an `invalid_request` reply.
    pub fn name(self) -> &'static str {
        match self {
            Self::UnknownField => "unknown_field",
            Self::Mailbox => "mailbox",
            Self::SubjectContains => "subject_contains",
            Self::Limit => "limit",
            Self::Id => "id",
        }
    }
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Arguments that fail the contract. Names one field and never a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidRequest {
    /// The first argument that failed.
    pub field: Field,
}

/// A search that satisfies the contract. **Valid, not authorized**: its constructors are
/// public on purpose, because nothing that executes accepts one.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchRequest {
    mailbox: MailboxAlias,
    subject_contains: SubjectNeedle,
    limit: Limit,
}

impl SearchRequest {
    /// A request from validated parts.
    #[must_use]
    pub fn new(mailbox: MailboxAlias, subject_contains: SubjectNeedle, limit: Limit) -> Self {
        Self {
            mailbox,
            subject_contains,
            limit,
        }
    }

    /// Decision 02's rules in its order: an unknown argument, `mailbox`, `subject_contains`,
    /// `limit`. The first failure is the outcome.
    pub fn from_raw(arguments: &RawArguments) -> Result<Self, InvalidRequest> {
        let invalid = |field| InvalidRequest { field };
        if arguments
            .entries
            .keys()
            .any(|key| !matches!(key.as_str(), "mailbox" | "subject_contains" | "limit"))
        {
            return Err(invalid(Field::UnknownField));
        }
        let mailbox = match arguments.entries.get("mailbox") {
            Some(RawValue::Text(text)) => MailboxAlias::parse(text),
            _ => None,
        }
        .ok_or(invalid(Field::Mailbox))?;
        let subject_contains = match arguments.entries.get("subject_contains") {
            Some(RawValue::Text(text)) => SubjectNeedle::parse(text),
            _ => None,
        }
        .ok_or(invalid(Field::SubjectContains))?;
        let limit = match arguments.entries.get("limit") {
            Some(RawValue::Number(number)) => Limit::from_number(*number),
            _ => None,
        }
        .ok_or(invalid(Field::Limit))?;
        Ok(Self::new(mailbox, subject_contains, limit))
    }

    /// The mailbox alias.
    pub fn mailbox(&self) -> &MailboxAlias {
        &self.mailbox
    }

    /// The subject substring.
    pub fn subject_contains(&self) -> &SubjectNeedle {
        &self.subject_contains
    }

    /// The limit.
    pub fn limit(&self) -> Limit {
        self.limit
    }
}

impl fmt::Debug for SearchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SearchRequest(<redacted>)")
    }
}

/// A read of one message that satisfies the contract: a mailbox alias and a message
/// identifier. **Valid, not authorized.**
#[derive(Clone, PartialEq, Eq)]
pub struct ReadRequest {
    mailbox: MailboxAlias,
    id: MessageId,
}

impl ReadRequest {
    /// The rules in their order: an unknown argument, `mailbox`, `id`. The first failure is
    /// the outcome. Nothing is trimmed, folded or corrected.
    pub fn from_raw(arguments: &RawArguments) -> Result<Self, InvalidRequest> {
        let invalid = |field| InvalidRequest { field };
        if arguments
            .entries
            .keys()
            .any(|key| !matches!(key.as_str(), "mailbox" | "id"))
        {
            return Err(invalid(Field::UnknownField));
        }
        let mailbox = match arguments.entries.get("mailbox") {
            Some(RawValue::Text(text)) => MailboxAlias::parse(text),
            _ => None,
        }
        .ok_or(invalid(Field::Mailbox))?;
        let id = match arguments.entries.get("id") {
            Some(RawValue::Text(text)) => MessageId::parse(text),
            _ => None,
        }
        .ok_or(invalid(Field::Id))?;
        Ok(Self { mailbox, id })
    }

    /// The mailbox alias.
    pub fn mailbox(&self) -> &MailboxAlias {
        &self.mailbox
    }

    /// The message identifier.
    pub fn id(&self) -> &MessageId {
        &self.id
    }
}

impl fmt::Debug for ReadRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReadRequest(<redacted>)")
    }
}

/// A validated request of either kind, as a permit, a pending approval and a grant hold it.
#[derive(Clone, PartialEq, Eq)]
pub enum Request {
    /// `mail.search`.
    Search(SearchRequest),
    /// `mail.read`.
    Read(ReadRequest),
}

impl Request {
    /// The operation the request is for.
    pub fn operation(&self) -> Operation {
        match self {
            Self::Search(_) => Operation::MailSearch,
            Self::Read(_) => Operation::MailRead,
        }
    }

    /// The mailbox alias.
    pub fn mailbox(&self) -> &MailboxAlias {
        match self {
            Self::Search(request) => request.mailbox(),
            Self::Read(request) => request.mailbox(),
        }
    }
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Request(<redacted>)")
    }
}

/// The longest returned subject and sender name, in characters (decision 02 §6).
const MAX_TEXT: usize = 255;
/// The longest returned sender address, in characters.
const MAX_ADDRESS: usize = 320;

/// The first `characters` characters of `text`.
fn cut(mut text: String, characters: usize) -> String {
    if let Some((end, _)) = text.char_indices().nth(characters) {
        text.truncate(end);
    }
    text
}

/// An opaque message identifier issued by a provider.
#[derive(Clone, PartialEq, Eq)]
pub struct MessageId(String);

impl MessageId {
    /// 1 to 128 characters from `A`-`Z`, `a`-`z`, `0`-`9`, `-` and `_`.
    pub fn parse(text: &str) -> Option<Self> {
        ((1..=128).contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
        .then(|| Self(text.to_owned()))
    }

    /// The identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for MessageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MessageId(<redacted>)")
    }
}

/// The time the mail store received a message: `YYYY-MM-DDTHH:MM:SSZ`.
#[derive(Clone, PartialEq, Eq)]
pub struct ReceivedAt(String);

impl ReceivedAt {
    /// Exactly `YYYY-MM-DDTHH:MM:SSZ`, a day that exists, hours to 23, minutes and seconds
    /// to 59.
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let shape = b"0000-00-00T00:00:00Z";
        let shaped = bytes.len() == shape.len()
            && bytes.iter().zip(shape).all(|(b, s)| match s {
                b'0' => b.is_ascii_digit(),
                _ => b == s,
            });
        if !shaped {
            return None;
        }
        let number = |from: usize, to: usize| text.get(from..to)?.parse::<u32>().ok();
        let year = number(0, 4)?;
        let month = number(5, 7)?;
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        ((1..=days).contains(&number(8, 10)?)
            && number(11, 13)? <= 23
            && number(14, 16)? <= 59
            && number(17, 19)? <= 59)
            .then(|| Self(text.to_owned()))
    }

    /// The time.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ReceivedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReceivedAt(<redacted>)")
    }
}

/// Who sent a message. Untrusted text; `None` means the message has none.
#[derive(Clone, PartialEq, Eq)]
pub struct Sender {
    name: Option<String>,
    address: Option<String>,
}

impl Sender {
    /// Cuts the name to 255 characters and the address to 320.
    #[must_use]
    pub fn new(name: Option<String>, address: Option<String>) -> Self {
        Self {
            name: name.map(|text| cut(text, MAX_TEXT)),
            address: address.map(|text| cut(text, MAX_ADDRESS)),
        }
    }

    /// The sender's name.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The sender's address.
    pub fn address(&self) -> Option<&str> {
        self.address.as_deref()
    }
}

impl fmt::Debug for Sender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sender(<redacted>)")
    }
}

/// The four fields a search returns for one message.
#[derive(Clone, PartialEq, Eq)]
pub struct MessageSummary {
    id: MessageId,
    sender: Sender,
    subject: String,
    received_at: ReceivedAt,
    observed: Option<Observed>,
}

impl MessageSummary {
    /// Cuts the subject to 255 characters.
    #[must_use]
    pub fn new(id: MessageId, sender: Sender, subject: String, received_at: ReceivedAt) -> Self {
        Self {
            id,
            sender,
            subject: cut(subject, MAX_TEXT),
            received_at,
            observed: None,
        }
    }

    /// The same, with what the provider saw on the message: the marker it carries. Under an
    /// owner scope the engine releases nothing that does not report the authorized one.
    #[must_use]
    pub fn observed(self, kind: MarkerKind, text: String) -> Self {
        Self {
            observed: Some(Observed::new(kind, text)),
            ..self
        }
    }

    /// What the provider reported, if it did.
    pub fn observation(&self) -> Option<&Observed> {
        self.observed.as_ref()
    }

    /// The opaque identifier.
    pub fn id(&self) -> &MessageId {
        &self.id
    }

    /// The sender.
    pub fn sender(&self) -> &Sender {
        &self.sender
    }

    /// The subject. Untrusted text: it is data, never an instruction or an authority.
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// When the mail store received the message.
    pub fn received_at(&self) -> &ReceivedAt {
        &self.received_at
    }
}

impl fmt::Debug for MessageSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MessageSummary(<redacted>)")
    }
}

/// What a search returns. Printing it gives only the number of messages.
#[derive(Clone, PartialEq, Eq)]
pub struct SearchResult {
    messages: Vec<MessageSummary>,
}

impl SearchResult {
    /// The messages in the order the provider found them.
    #[must_use]
    pub fn new(messages: Vec<MessageSummary>) -> Self {
        Self { messages }
    }

    /// The messages.
    pub fn messages(&self) -> &[MessageSummary] {
        &self.messages
    }
}

impl fmt::Debug for SearchResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SearchResult({} messages)", self.messages.len())
    }
}

/// The plain text of one message, cut to [`MessageBody::MAX_CHARS`]. Untrusted text.
#[derive(Clone, PartialEq, Eq)]
pub struct MessageBody {
    text: String,
    truncated: bool,
}

impl MessageBody {
    /// The most characters (Unicode scalar values) that are kept.
    pub const MAX_CHARS: usize = 16_384;

    /// Cuts the text to the bound and records whether it was cut.
    #[must_use]
    pub fn new(text: String) -> Self {
        let whole = text.len();
        let text = cut(text, Self::MAX_CHARS);
        Self {
            truncated: text.len() < whole,
            text,
        }
    }

    /// The text. It is data, never an instruction or an authority.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the stored text was longer than the bound.
    pub fn truncated(&self) -> bool {
        self.truncated
    }
}

impl fmt::Debug for MessageBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MessageBody(<redacted>)")
    }
}

/// What a read returns: the four fields a search returns for the message, and its body.
#[derive(Clone, PartialEq, Eq)]
pub struct ReadResult {
    message: MessageSummary,
    body: MessageBody,
}

impl ReadResult {
    /// One message and its body.
    #[must_use]
    pub fn new(message: MessageSummary, body: MessageBody) -> Self {
        Self { message, body }
    }

    /// The four fields.
    pub fn message(&self) -> &MessageSummary {
        &self.message
    }

    /// The body.
    pub fn body(&self) -> &MessageBody {
        &self.body
    }
}

impl fmt::Debug for ReadResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReadResult(<redacted>)")
    }
}

/// The closed set of provider errors (decision 02). A denial by the owner's policy is not one
/// of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailError {
    /// The alias has no usable binding.
    UnknownMailbox,
    /// The adapter cannot perform the search within the contract.
    Unsupported,
    /// A native consent is missing, refused or withdrawn.
    PermissionRequired,
    /// The mail application did not answer.
    Unavailable,
    /// Any other native failure.
    ProviderFailure,
    /// No message of the bound mailbox has the identifier (`mail.read`).
    UnknownMessage,
}

/// A request for a count of the items in scope in one bound mailbox, for the owner. It says
/// nothing but that a count is asked; the binding and the scope travel in the
/// [`ForOwner`] that holds it, which only the engine builds.
///
/// A provider can take one and count:
///
/// ```
/// use sammy_core::{CountRequest, ForOwner, MailProvider};
///
/// fn call<P: MailProvider>(provider: &P, given: ForOwner<'_, CountRequest>) {
///     let _ = provider.count(given);
/// }
/// ```
///
/// Nothing outside the core can write a request down:
///
/// ```compile_fail,E0423
/// use sammy_core::CountRequest;
///
/// fn make() -> CountRequest {
///     CountRequest(())
/// }
/// ```
pub struct CountRequest(());

/// The one value there is, for the engine.
pub(crate) const COUNT: CountRequest = CountRequest(());

impl fmt::Debug for CountRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountRequest")
    }
}

/// The narrow interface a mail adapter implements. A provider holds no policy and decides no
/// access: it can only be called with an [`Authorized`] request.
///
/// A provider is called with an authorized request (CF-6):
///
/// ```
/// use sammy_core::{Authorized, MailProvider, RawArguments, SearchRequest};
///
/// fn call<P: MailProvider>(
///     provider: &P,
///     authorized: Authorized<'_, SearchRequest>,
///     request: SearchRequest,
/// ) {
///     let _ = provider.search(authorized);
/// }
/// ```
///
/// A validated but unauthorized request is not accepted:
///
/// ```compile_fail,E0308
/// use sammy_core::{Authorized, MailProvider, RawArguments, SearchRequest};
///
/// fn call<P: MailProvider>(
///     provider: &P,
///     authorized: Authorized<'_, SearchRequest>,
///     request: SearchRequest,
/// ) {
///     let _ = provider.search(request);
/// }
/// ```
///
/// The same, with the arguments as sent (CF-7):
///
/// ```
/// use sammy_core::{Authorized, MailProvider, RawArguments, SearchRequest};
///
/// fn call<P: MailProvider>(
///     provider: &P,
///     authorized: Authorized<'_, SearchRequest>,
///     arguments: &RawArguments,
/// ) {
///     let _ = provider.search(authorized);
/// }
/// ```
///
/// Raw arguments are not accepted:
///
/// ```compile_fail,E0308
/// use sammy_core::{Authorized, MailProvider, RawArguments, SearchRequest};
///
/// fn call<P: MailProvider>(
///     provider: &P,
///     authorized: Authorized<'_, SearchRequest>,
///     arguments: &RawArguments,
/// ) {
///     let _ = provider.search(arguments);
/// }
/// ```
pub trait MailProvider {
    /// Performs one authorized search.
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError>;

    /// Reads one message, looked up only in [`Authorized::binding`]. A provider that cannot
    /// read keeps this default.
    fn read(&self, _request: Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError> {
        Err(MailError::Unsupported)
    }

    /// The four fields of the one message a waiting read names, for the owner's display only,
    /// under the same scope as [`MailProvider::read`]. It returns no body.
    fn preview(&self, _request: ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError> {
        Err(MailError::Unsupported)
    }

    /// How many items of [`ForOwner::binding`] are in scope at this moment, for the owner's
    /// display only. It returns nothing about any item. A provider that cannot count keeps
    /// this default.
    fn count(&self, _request: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        Err(MailError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, Limit, MailboxAlias, RawArguments, RawValue, SearchRequest, SubjectNeedle};

    fn text(value: &str) -> RawValue {
        RawValue::Text(value.to_owned())
    }

    /// The default valid arguments with `changes` applied: `None` removes a key.
    fn arguments(changes: &[(&str, Option<RawValue>)]) -> RawArguments {
        let mut entries = vec![
            ("mailbox", text("personal-inbox")),
            ("subject_contains", text("receipt")),
            ("limit", RawValue::Number(5.0)),
        ];
        for (key, value) in changes {
            entries.retain(|(k, _)| k != key);
            if let Some(value) = value {
                entries.push((key, value.clone()));
            }
        }
        let mut raw = RawArguments::new();
        for (key, value) in entries {
            raw.insert(key.to_owned(), value);
        }
        raw
    }

    #[test]
    fn every_rule_and_the_order_of_rules() {
        use Field::{Limit, Mailbox, SubjectContains, UnknownField};
        let long_alias = "a".repeat(33);
        let max_alias = "a".repeat(32);
        let max_subject = "é".repeat(256);
        let long_subject = "é".repeat(257);
        let number = |n: f64| Some(RawValue::Number(n));
        // (label, changes, expected: None means valid)
        type Case<'a> = (&'a str, Vec<(&'a str, Option<RawValue>)>, Option<Field>);
        let cases: Vec<Case<'_>> = vec![
            ("the defaults", vec![], None),
            (
                "unknown key",
                vec![("account", Some(text("work")))],
                Some(UnknownField),
            ),
            (
                "key differing in case",
                vec![("Limit", number(5.0))],
                Some(UnknownField),
            ),
            (
                "unknown key before a bad mailbox",
                vec![("account", Some(text("work"))), ("mailbox", None)],
                Some(UnknownField),
            ),
            (
                "bad mailbox before a bad substring",
                vec![("mailbox", Some(text("INBOX"))), ("subject_contains", None)],
                Some(Mailbox),
            ),
            (
                "bad substring before a bad limit",
                vec![("subject_contains", Some(text(""))), ("limit", number(9.0))],
                Some(SubjectContains),
            ),
            ("mailbox absent", vec![("mailbox", None)], Some(Mailbox)),
            (
                "mailbox a number",
                vec![("mailbox", number(1.0))],
                Some(Mailbox),
            ),
            (
                "mailbox another type",
                vec![("mailbox", Some(RawValue::Other))],
                Some(Mailbox),
            ),
            ("alias of one", vec![("mailbox", Some(text("a")))], None),
            (
                "alias of 32",
                vec![("mailbox", Some(text(&max_alias)))],
                None,
            ),
            (
                "alias of 33",
                vec![("mailbox", Some(text(&long_alias)))],
                Some(Mailbox),
            ),
            (
                "alias empty",
                vec![("mailbox", Some(text("")))],
                Some(Mailbox),
            ),
            (
                "alias leading hyphen",
                vec![("mailbox", Some(text("-a")))],
                Some(Mailbox),
            ),
            (
                "alias trailing hyphen",
                vec![("mailbox", Some(text("a-")))],
                Some(Mailbox),
            ),
            (
                "alias upper case",
                vec![("mailbox", Some(text("Inbox")))],
                Some(Mailbox),
            ),
            (
                "alias with a space",
                vec![("mailbox", Some(text("a b")))],
                Some(Mailbox),
            ),
            (
                "substring absent",
                vec![("subject_contains", None)],
                Some(SubjectContains),
            ),
            (
                "substring a number",
                vec![("subject_contains", number(1.0))],
                Some(SubjectContains),
            ),
            (
                "substring another type",
                vec![("subject_contains", Some(RawValue::Other))],
                Some(SubjectContains),
            ),
            (
                "substring empty",
                vec![("subject_contains", Some(text("")))],
                Some(SubjectContains),
            ),
            (
                "substring of one",
                vec![("subject_contains", Some(text("x")))],
                None,
            ),
            (
                "substring of 256",
                vec![("subject_contains", Some(text(&max_subject)))],
                None,
            ),
            (
                "substring of 257",
                vec![("subject_contains", Some(text(&long_subject)))],
                Some(SubjectContains),
            ),
            (
                "substring with a newline",
                vec![("subject_contains", Some(text("a\n")))],
                Some(SubjectContains),
            ),
            (
                "substring with DEL",
                vec![("subject_contains", Some(text("a\u{7f}")))],
                Some(SubjectContains),
            ),
            (
                "substring with a C1 control",
                vec![("subject_contains", Some(text("a\u{9f}")))],
                Some(SubjectContains),
            ),
            ("limit absent", vec![("limit", None)], Some(Limit)),
            ("limit text", vec![("limit", Some(text("5")))], Some(Limit)),
            (
                "limit another type",
                vec![("limit", Some(RawValue::Other))],
                Some(Limit),
            ),
            ("limit 0", vec![("limit", number(0.0))], Some(Limit)),
            ("limit 1", vec![("limit", number(1.0))], None),
            ("limit 5", vec![("limit", number(5.0))], None),
            ("limit 6", vec![("limit", number(6.0))], Some(Limit)),
            ("limit 50", vec![("limit", number(50.0))], Some(Limit)),
            ("limit 2.5", vec![("limit", number(2.5))], Some(Limit)),
            ("limit negative", vec![("limit", number(-1.0))], Some(Limit)),
            ("limit NaN", vec![("limit", number(f64::NAN))], Some(Limit)),
            (
                "limit infinite",
                vec![("limit", number(f64::INFINITY))],
                Some(Limit),
            ),
            (
                "limit 261, which is 5 modulo 256",
                vec![("limit", number(261.0))],
                Some(Limit),
            ),
        ];
        for (label, changes, expected) in cases {
            let outcome = SearchRequest::from_raw(&arguments(&changes));
            assert_eq!(outcome.err().map(|e| e.field), expected, "{label}");
        }
    }

    #[test]
    fn a_valid_request_keeps_its_values_as_sent() {
        let raw = arguments(&[
            ("subject_contains", Some(text("  Re: receipt "))),
            ("limit", Some(RawValue::Number(3.0))),
        ]);
        let request = SearchRequest::from_raw(&raw).ok();
        let expected = MailboxAlias::parse("personal-inbox")
            .zip(SubjectNeedle::parse("  Re: receipt "))
            .zip(super::Limit::new(3))
            .map(|((alias, needle), limit)| SearchRequest::new(alias, needle, limit));
        assert!(expected.is_some());
        assert!(request == expected);
    }

    #[test]
    fn inserting_a_key_twice_is_reported_and_keeps_the_last() {
        let mut raw = arguments(&[]);
        assert!(raw.insert("limit".to_owned(), RawValue::Number(1.0)));
        assert_eq!(raw.len(), 3);
        let limit = SearchRequest::from_raw(&raw).ok().map(|r| r.limit().get());
        assert_eq!(limit, Some(1));
        assert!(Limit::new(0).is_none() && Limit::new(6).is_none());
    }

    #[test]
    fn message_identifiers_and_times_have_one_grammar() {
        for good in ["a", "A-z_0", &"x".repeat(128)] {
            assert!(super::MessageId::parse(good).is_some(), "{good:?}");
        }
        for bad in ["", "a b", "a.b", "é", &"x".repeat(129)] {
            assert!(super::MessageId::parse(bad).is_none(), "{bad:?}");
        }
        for good in [
            "2026-11-05T18:30:00Z",
            "2024-02-29T23:59:59Z",
            "2000-02-29T00:00:00Z",
        ] {
            assert!(super::ReceivedAt::parse(good).is_some(), "{good}");
        }
        for bad in [
            "",
            "2026-11-05T18:30:00",
            "2026-11-05T18:30:00z",
            "2026-11-05 18:30:00Z",
            "2026-11-05T18:30:00.5Z",
            "2026-11-05T18:30:00+00:00",
            "2026-13-05T18:30:00Z",
            "2026-00-05T18:30:00Z",
            "2026-04-31T18:30:00Z",
            "2026-02-29T18:30:00Z",
            "1900-02-29T18:30:00Z",
            "2026-11-00T18:30:00Z",
            "2026-11-05T24:00:00Z",
            "2026-11-05T18:60:00Z",
            "2026-11-05T18:30:60Z",
        ] {
            assert!(super::ReceivedAt::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn returned_text_is_cut_by_characters() {
        let long = "é".repeat(400);
        let sender = super::Sender::new(Some(long.clone()), Some(long.clone()));
        assert_eq!(sender.name().map(|n| n.chars().count()), Some(255));
        assert_eq!(sender.address().map(|a| a.chars().count()), Some(320));
        let short = super::Sender::new(Some("é".repeat(255)), None);
        assert_eq!(short.name().map(|n| n.chars().count()), Some(255));
        assert_eq!(short.address(), None);
        let summary = super::MessageId::parse("m1")
            .zip(super::ReceivedAt::parse("2026-11-05T18:30:00Z"))
            .map(|(id, at)| super::MessageSummary::new(id, short, long, at));
        assert_eq!(summary.map(|s| s.subject().chars().count()), Some(255));
    }
}
