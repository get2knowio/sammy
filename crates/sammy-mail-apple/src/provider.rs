//! One authorized search (contracts/apple-mail-provider.md §6 and §7).

use std::collections::HashSet;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, TryLockError};

use sammy_core::{
    Authorized, CountRequest, ForOwner, ItemCount, MailError, MailProvider, MarkerKind,
    MessageSummary, OwnerScope, SearchRequest, SearchResult, Sender,
};

use crate::answer::{self, Answer, HeaderRecord, Kind};
use crate::ids::{self, IdSource, ProcessKey};
use crate::normalize;
use crate::script::FixedScript;
use crate::transport::{Target, Transport, TransportError};

/// The provider: a [`Transport`] to Mail and a source of identifiers. It holds no policy, reads
/// no clock, file or environment variable and keeps no message after a call. It implements
/// `search` only: `read` and `preview` answer [`MailError::Unsupported`].
pub struct AppleMailProvider<T, I = ProcessKey> {
    transport: T,
    ids: I,
    /// Held while the transport runs: one question to Mail at a time.
    turn: Mutex<()>,
    calls: AtomicU64,
}

impl<T, I> AppleMailProvider<T, I> {
    /// A provider over `transport`, identifying messages with `ids`.
    #[must_use]
    pub fn new(transport: T, ids: I) -> Self {
        Self {
            transport,
            ids,
            turn: Mutex::new(()),
            calls: AtomicU64::new(0),
        }
    }

    /// How many times `search` has been entered.
    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }
}

impl<T, I> fmt::Debug for AppleMailProvider<T, I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AppleMailProvider({} calls)", self.calls())
    }
}

/// The error of a transport that brought back no answer.
fn not_answered(error: TransportError) -> MailError {
    match error {
        TransportError::Unsupported | TransportError::TooLarge => MailError::Unsupported,
        TransportError::NotStarted | TransportError::TimedOut => MailError::Unavailable,
    }
}

/// The error of a failure the script states. Which numbers macOS uses for what is unverified
/// (docs/verification/macos.md, steps N06 and N07); a number not listed here is a provider
/// failure.
fn failure(kind: Kind) -> MailError {
    match kind {
        Kind::AccountMissing
        | Kind::AccountAmbiguous
        | Kind::MailboxMissing
        | Kind::MailboxAmbiguous => MailError::UnknownMailbox,
        Kind::NotRunning | Kind::NoApplication => MailError::Unavailable,
        // The script's own time limit: as the runner's is told (spec 011).
        Kind::TimedOut => MailError::Unavailable,
        Kind::TooMany => MailError::Unsupported,
        // Consent refused, or needed and not asked for.
        Kind::Event(-1743 | -1744) => MailError::PermissionRequired,
        // The application is not running, or did not answer in time.
        Kind::Event(-600 | -1712) => MailError::Unavailable,
        Kind::Changed | Kind::Internal | Kind::Event(_) => MailError::ProviderFailure,
    }
}

/// The stamp of what is read of `mailbox` under `scope`, or why it may not be read. Only a
/// mailbox can be the marker here, and it is the binding's own (the policy's check 22, and once
/// more here): a mark is refused by the provider itself, whatever its host reported.
fn addressed<'s>(
    scope: Option<&'s OwnerScope>,
    mailbox: &str,
) -> Result<Option<&'s str>, MailError> {
    match scope {
        None => Ok(None),
        Some(scope) if scope.kind() != MarkerKind::Container => Err(MailError::Unsupported),
        Some(scope) if scope.marker().as_str() != mailbox => Err(MailError::UnknownMailbox),
        Some(scope) => Ok(Some(scope.marker().as_str())),
    }
}

impl<T: Transport, I> AppleMailProvider<T, I> {
    /// One run of the fixed script in the `turn` taken for it, one at a time, and what it
    /// answered.
    fn ask(
        &self,
        turn: MutexGuard<'_, ()>,
        target: &Target<'_>,
    ) -> Result<Result<Vec<HeaderRecord>, Failure>, MailError> {
        let bytes = self.transport.run(&FixedScript::search(), target);
        drop(turn);
        let bytes = match bytes {
            Ok(bytes) => bytes,
            Err(TransportError::TooLarge) => return Ok(Err(Failure::OverTheBound)),
            Err(error) => return Err(not_answered(error)),
        };
        match answer::parse(&bytes) {
            Ok(Answer::Messages(records)) => Ok(Ok(records)),
            Ok(Answer::Failed(Kind::TooMany)) => Ok(Err(Failure::OverTheBound)),
            Ok(Answer::Failed(kind)) => Err(failure(kind)),
            Err(_) => Err(MailError::ProviderFailure),
        }
    }
}

/// The one failure a search and a count tell differently: more than a bound allows. A search of
/// such a mailbox is unsupported; its count is unavailable.
enum Failure {
    OverTheBound,
}

/// Every message of the answer, normalized. The whole answer is refused if Mail reports one
/// identifier twice, two messages get one identifier, or a time is out of range.
fn summaries<I: IdSource>(
    records: &[HeaderRecord],
    account: &str,
    mailbox: &str,
    source: &I,
) -> Result<Vec<MessageSummary>, MailError> {
    let mut natives = HashSet::new();
    let mut digests = HashSet::new();
    records
        .iter()
        .map(|record| {
            let digest = source.digest(account, mailbox, &record.native);
            if !natives.insert(record.native.as_str()) || !digests.insert(digest) {
                return Err(MailError::ProviderFailure);
            }
            let id = ids::message_id(digest).ok_or(MailError::ProviderFailure)?;
            let text = |units: &Option<Vec<u16>>| units.as_deref().map(normalize::decode);
            let (name, address) = normalize::sender(&text(&record.sender).unwrap_or_default());
            let received_at =
                normalize::received_at(record.received_ms).ok_or(MailError::ProviderFailure)?;
            Ok(MessageSummary::new(
                id,
                Sender::new(name, address),
                text(&record.subject).unwrap_or_default(),
                received_at,
            ))
        })
        .collect()
}

impl<T: Transport, I: IdSource> MailProvider for AppleMailProvider<T, I> {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.calls.fetch_add(1, Ordering::SeqCst);

        // Scope: the binding's two values, and nothing of the request, are what Mail is given.
        let binding = request.binding();
        let (account, mailbox) = (binding.account(), binding.mailbox());
        // Before Mail is asked: a scope this provider cannot apply releases nothing. Under a
        // mailbox as the marker Mail is asked exactly what it is asked without one.
        let stamp = addressed(request.scope(), mailbox)?;
        let turn = self.turn.lock().map_err(|_| MailError::ProviderFailure)?;
        let records = self
            .ask(turn, &Target::new(account, mailbox))?
            .map_err(|Failure::OverTheBound| MailError::Unsupported)?;
        let mut found = summaries(&records, account, mailbox, &self.ids)?;

        // Only now is the request read: matching, order and limit of decision 02, in that
        // order. Only ASCII letters are compared without regard to case, and the subject is
        // the one that is returned, already cut.
        let request = request.request();
        let needle = request.subject_contains().as_str().to_ascii_lowercase();
        found.retain(|message| message.subject().to_ascii_lowercase().contains(&needle));
        // In the fixed time format, text order is time order.
        found.sort_by(|a, b| {
            b.received_at()
                .as_str()
                .cmp(a.received_at().as_str())
                .then_with(|| a.id().as_str().cmp(b.id().as_str()))
        });
        found.truncate(usize::from(request.limit().get()));
        // The script's answer does not name the mailbox: the stamp is the one it was asked for.
        if let Some(name) = stamp {
            found = found
                .into_iter()
                .map(|summary| summary.observed(MarkerKind::Container, name.to_owned()))
                .collect();
        }
        Ok(SearchResult::new(found))
    }

    /// For the owner's view (spec 015): one run of the fixed script, and the number of messages
    /// it answered with. Nothing of a message is kept. It never waits for other work in Mail: the
    /// owner's endpoint is held while it runs, and callers must not be able to lengthen that.
    fn count(&self, request: ForOwner<'_, CountRequest>) -> Result<ItemCount, MailError> {
        let binding = request.binding();
        let (account, mailbox) = (binding.account(), binding.mailbox());
        if addressed(request.scope(), mailbox)?.is_none() {
            return Err(MailError::Unsupported);
        }
        let turn = self.turn.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => MailError::Unavailable,
            TryLockError::Poisoned(_) => MailError::ProviderFailure,
        })?;
        let records = self
            .ask(turn, &Target::new(account, mailbox))?
            .map_err(|Failure::OverTheBound| MailError::Unavailable)?;
        u64::try_from(records.len())
            .map(ItemCount::new)
            .map_err(|_| MailError::ProviderFailure)
    }
}

#[cfg(test)]
mod tests {
    use sammy_core::{BindingDraft, MailError, MarkerKind, OwnerScopeDraft, Policy, PolicyDraft};

    use super::{addressed, summaries};
    use crate::answer::HeaderRecord;
    use crate::ids::{IdSource, ProcessKey};

    struct Constant;

    impl IdSource for Constant {
        fn digest(&self, _account: &str, _mailbox: &str, _native: &str) -> u64 {
            7
        }
    }

    fn record(native: &str, received_ms: i64) -> HeaderRecord {
        HeaderRecord {
            native: native.to_owned(),
            received_ms,
            subject: None,
            sender: None,
        }
    }

    /// A23, and the year's range of A24.
    #[test]
    fn a23_one_identifier_twice_refuses_the_answer() {
        let key = ProcessKey::new();
        let of = |records: &[HeaderRecord]| summaries(records, "a", "INBOX", &key);
        assert_eq!(
            of(&[record("1", 0), record("2", 0)]).map(|m| m.len()),
            Ok(2)
        );
        assert_eq!(
            of(&[record("1", 0), record("1", 1)]),
            Err(MailError::ProviderFailure)
        );
        assert_eq!(
            summaries(&[record("1", 0), record("2", 0)], "a", "INBOX", &Constant),
            Err(MailError::ProviderFailure)
        );
        assert_eq!(
            of(&[record("1", 253_402_300_800_000)]),
            Err(MailError::ProviderFailure)
        );
    }

    fn policy(kind: &str, marker: &str, mailbox: &str) -> Policy {
        Policy::new(PolicyDraft {
            revision: 1,
            profile: "local".to_owned(),
            bindings: vec![BindingDraft {
                alias: "a".to_owned(),
                account: "synthetic-account".to_owned(),
                mailbox: mailbox.to_owned(),
            }],
            rules: Vec::new(),
            remote_rules: Vec::new(),
            owner_scope: Some(OwnerScopeDraft {
                kind: kind.to_owned(),
                marker: marker.to_owned(),
            }),
        })
        .expect("a valid policy")
    }

    /// Spec 015, contracts/native-providers.md §1.2, step 1. No policy that loads reaches the
    /// second refusal, because its check 22 comes first, so it is shown on the function.
    #[test]
    fn only_the_marker_character_for_character_is_addressed() {
        assert_eq!(addressed(None, "AI OK"), Ok(None));
        let marked = policy("container", "Caf\u{e9} AI", "Caf\u{e9} AI");
        let scope = marked.owner_scope();
        assert_eq!(scope.map(|scope| scope.kind()), Some(MarkerKind::Container));
        assert_eq!(addressed(scope, "Caf\u{e9} AI"), Ok(Some("Caf\u{e9} AI")));
        for other in [
            "caf\u{e9} ai",
            "Caf\u{e9} AI ",
            "Caf\u{e9}  AI",
            // The same name to look at, with the accent as a character of its own.
            "Cafe\u{301} AI",
            "INBOX",
            "",
        ] {
            assert_eq!(
                addressed(scope, other),
                Err(MailError::UnknownMailbox),
                "{other:?}"
            );
        }
        // A mark is refused even where its text is the mailbox's name.
        let mark = policy("mark", "INBOX", "INBOX");
        assert_eq!(
            addressed(mark.owner_scope(), "INBOX"),
            Err(MailError::Unsupported)
        );
    }
}
