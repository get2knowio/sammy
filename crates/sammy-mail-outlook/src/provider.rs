//! One authorized search (contracts/outlook-provider.md §6 and §7).

use std::collections::HashSet;
use std::fmt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use sammy_core::{
    Authorized, MailError, MailProvider, MessageSummary, SearchRequest, SearchResult, Sender,
};

use crate::answer::{self, Answer, HeaderRecord, Kind};
use crate::ids::{self, IdSource, ProcessKey};
use crate::normalize;
use crate::profile::Profile;
use crate::script::FixedScript;
use crate::transport::{Target, Transport, TransportError};

/// The provider: a [`Transport`] to Outlook, a source of identifiers and the owner's profile.
/// It holds no policy, reads no clock, file or environment variable and keeps no message after a
/// call. It implements `search` only: `read` and `preview` answer [`MailError::Unsupported`].
pub struct OutlookProvider<T, I = ProcessKey> {
    transport: T,
    ids: I,
    profile: Profile,
    /// Held while the transport runs: one question to Outlook at a time.
    turn: Mutex<()>,
    calls: AtomicU64,
}

impl<T, I> OutlookProvider<T, I> {
    /// A provider over `transport`, identifying messages with `ids`, for the owner's `profile`.
    #[must_use]
    pub fn new(transport: T, ids: I, profile: Profile) -> Self {
        Self {
            transport,
            ids,
            profile,
            turn: Mutex::new(()),
            calls: AtomicU64::new(0),
        }
    }

    /// How many times `search` has been entered.
    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }
}

impl<T, I> fmt::Debug for OutlookProvider<T, I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OutlookProvider({} calls)", self.calls())
    }
}

/// The hexadecimal digits of a store's fingerprint.
const FINGERPRINT: usize = 64;

/// The most digits of a folder's identifier: the most a binding value can hold.
const MOST_FOLDER: usize = 256;

/// Whether the binding's two values have the form classic Outlook's do: a fingerprint of 64
/// lowercase hexadecimal digits, and an identifier of 2 to 256 hexadecimal digits. Nothing else
/// is ever handed to the helper.
fn shaped(store: &str, folder: &str) -> bool {
    store.len() == FINGERPRINT
        && store
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        && (2..=MOST_FOLDER).contains(&folder.len())
        && folder.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The number taken for the Object Model Guard's refusal, 0x80040102 (research R9). Microsoft's
/// documentation names the error `MAPI_E_NOT_SUPPORTED` and gives no number: this one is
/// unverified and has never been observed.
const GUARD_REFUSAL: i64 = -2_147_221_246;

/// The error of a transport that brought back no answer (contracts/outlook-provider.md §6).
fn not_answered(error: TransportError) -> MailError {
    match error {
        TransportError::Unsupported | TransportError::TooLarge => MailError::Unsupported,
        TransportError::NotStarted | TransportError::TimedOut => MailError::Unavailable,
    }
}

/// The error of a failure the script states (the same table).
fn failure(kind: Kind) -> MailError {
    match kind {
        Kind::NotRunning | Kind::NotReachable | Kind::ProfileMismatch => MailError::Unavailable,
        Kind::NewOutlook | Kind::TooMany => MailError::Unsupported,
        Kind::StoreMissing | Kind::StoreAmbiguous | Kind::FolderMissing => {
            MailError::UnknownMailbox
        }
        Kind::Hresult(GUARD_REFUSAL) => MailError::PermissionRequired,
        Kind::Changed | Kind::Internal | Kind::Hresult(_) => MailError::ProviderFailure,
    }
}

/// Every message of the answer, normalized. The whole answer is refused if Outlook reports one
/// identifier twice, two messages get one identifier, or a time is out of range.
fn summaries<I: IdSource>(
    records: &[HeaderRecord],
    store: &str,
    folder: &str,
    source: &I,
) -> Result<Vec<MessageSummary>, MailError> {
    let mut natives = HashSet::new();
    let mut digests = HashSet::new();
    records
        .iter()
        .map(|record| {
            let digest = source.digest(store, folder, &record.native);
            if !natives.insert(record.native.as_str()) || !digests.insert(digest) {
                return Err(MailError::ProviderFailure);
            }
            let id = ids::message_id(digest).ok_or(MailError::ProviderFailure)?;
            let text = |units: &Option<Vec<u16>>| units.as_deref().map(normalize::decode);
            let (name, address) = normalize::sender(
                text(&record.name),
                text(&record.kind).as_deref(),
                text(&record.address),
            );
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

impl<T: Transport, I: IdSource> MailProvider for OutlookProvider<T, I> {
    fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError> {
        self.calls.fetch_add(1, Ordering::SeqCst);

        // This provider applies no kind of owner scope (spec 015) and refuses one itself,
        // whatever its host reported, before Outlook is asked.
        if request.scope().is_some() {
            return Err(MailError::Unsupported);
        }

        // Scope: the binding's two values and the owner's profile, and nothing of the request,
        // are what Outlook is given.
        let binding = request.binding();
        let (store, folder) = (binding.account(), binding.mailbox());
        if !shaped(store, folder) {
            return Err(MailError::UnknownMailbox);
        }
        let bytes = {
            let _turn = self.turn.lock().map_err(|_| MailError::ProviderFailure)?;
            let target = Target::new(&self.profile, store, folder);
            self.transport.run(&FixedScript::search(), &target)
        }
        .map_err(not_answered)?;
        let records = match answer::parse(&bytes) {
            Ok(Answer::Messages(records)) => records,
            Ok(Answer::Failed(kind)) => return Err(failure(kind)),
            Err(_) => return Err(MailError::ProviderFailure),
        };
        let mut found = summaries(&records, store, folder, &self.ids)?;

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
        Ok(SearchResult::new(found))
    }
}

#[cfg(test)]
mod tests {
    use sammy_core::MailError;

    use super::summaries;
    use crate::answer::HeaderRecord;
    use crate::ids::{IdSource, ProcessKey};

    struct Constant;

    impl IdSource for Constant {
        fn digest(&self, _store: &str, _folder: &str, _native: &str) -> u64 {
            7
        }
    }

    fn record(native: &str, received_ms: i64) -> HeaderRecord {
        HeaderRecord {
            native: native.to_owned(),
            received_ms,
            subject: None,
            name: None,
            kind: None,
            address: None,
        }
    }

    /// O22, and the year's range of O23.
    #[test]
    fn o22_one_identifier_twice_refuses_the_answer() {
        let key = ProcessKey::new();
        let of = |records: &[HeaderRecord]| summaries(records, "s", "f", &key);
        assert_eq!(
            of(&[record("1", 0), record("2", 0)]).map(|m| m.len()),
            Ok(2)
        );
        assert_eq!(
            of(&[record("1", 0), record("1", 1)]),
            Err(MailError::ProviderFailure)
        );
        assert_eq!(
            summaries(&[record("1", 0), record("2", 0)], "s", "f", &Constant),
            Err(MailError::ProviderFailure)
        );
        assert_eq!(
            of(&[record("1", 253_402_300_800_000)]),
            Err(MailError::ProviderFailure)
        );
    }
}
