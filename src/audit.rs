//! The audit log (contracts/audit-log.md): one line of JSON for each call and each act of the
//! owner. It records what was decided and what came of it, and nothing of what was asked for or
//! returned: no member of a [`Record`] can hold text that a caller or a message wrote. Each is
//! an enum, a number, or an identifier the owner wrote in the policy.
//!
//! It takes any writer. Which file that is, and who can read it, is the business of
//! [`crate::endpoint`] and `main`. The file is neither rotated nor tamper-evident.

use std::fmt;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use sammy_core::{MailError, Operation, PolicyRevision, Reason, RuleId};

use crate::approvals::ApprovalId;
use crate::clients::ClientName;
use crate::clock::Clock;

/// The most bytes of one line, its line feed included.
pub const MAX_RECORD_BYTES: usize = 512;

/// A closed set of names, each with the text it is written as.
macro_rules! names {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident => $text:literal,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name {
            $($(#[$vmeta])* #[doc = $text] $variant,)*
        }

        impl $name {
            /// Every value.
            pub const ALL: &'static [$name] = &[$($name::$variant,)*];

            /// The text written in a record.
            pub fn name(self) -> &'static str {
                match self {
                    $($name::$variant => $text,)*
                }
            }
        }
    };
}

names! {
    /// What happened.
    Event {
        ServiceStarted => "service_started",
        ServiceStopped => "service_stopped",
        Call => "call",
        ApprovalRequested => "approval_requested",
        ApprovalAnswered => "approval_answered",
        Revoked => "revoked",
        PolicyReloaded => "policy_reloaded",
        OwnerAttached => "owner_attached",
        OwnerDetached => "owner_detached",
        OwnerRejected => "owner_rejected",
        ClientRegistered => "client_registered",
        ClientRevoked => "client_revoked",
        CredentialsRefused => "credentials_refused",
        LimitReached => "limit_reached",
    }
}

names! {
    /// The operation a call named, or `other` for any name that is not one.
    Tool {
        Search => "mail.search",
        Read => "mail.read",
        Send => "mail.send",
        Other => "other",
    }
}

impl Tool {
    /// The tool of a name as sent. The name itself is never kept.
    pub fn of(name: &str) -> Self {
        match Operation::parse(name) {
            Some(Operation::MailSearch) => Self::Search,
            Some(Operation::MailRead) => Self::Read,
            Some(Operation::MailSend) => Self::Send,
            None => Self::Other,
        }
    }
}

names! {
    /// What was decided.
    DecisionCode {
        Allow => "allow",
        Ask => "ask",
        Deny => "deny",
    }
}

names! {
    /// What came of a call.
    OutcomeCode {
        Served => "served",
        Refused => "refused",
        Failed => "failed",
        Suppressed => "suppressed",
        Abandoned => "abandoned",
    }
}

names! {
    /// Why. The union of audit-log.md §4 and §6 and the core's reason codes.
    ReasonCode {
        Started => "started",
        Stopped => "stopped",
        AllowedByRule => "allowed_by_rule",
        AwaitingOwner => "awaiting_owner",
        Approved => "approved",
        DeniedByOwner => "denied_by_owner",
        ApprovalTimeout => "approval_timeout",
        ApprovalUnavailable => "approval_unavailable",
        PreviewFailed => "preview_failed",
        Installed => "installed",
        Unchanged => "unchanged",
        Locked => "locked",
        Attached => "attached",
        Detached => "detached",
        BadGreeting => "bad_greeting",
        Revoked => "revoked",
        UnknownCaller => "unknown_caller",
        PolicyUnavailable => "policy_unavailable",
        UnknownOperation => "unknown_operation",
        OperationNotGranted => "operation_not_granted",
        OperationDenied => "operation_denied",
        OperationUnavailable => "operation_unavailable",
        InvalidRequest => "invalid_request",
        DeniedByRule => "denied_by_rule",
        NoMatchingRule => "no_matching_rule",
        Unsupported => "unsupported",
        PermissionRequired => "permission_required",
        PolicyChanged => "policy_changed",
        CallerGone => "caller_gone",
        GrantExpired => "grant_expired",
        GrantMismatch => "grant_mismatch",
        Registered => "registered",
        ClientRevoked => "client_revoked",
        CredentialExpired => "credential_expired",
        UnknownCredential => "unknown_credential",
        RateLimit => "rate_limit",
        WaitingLimit => "waiting_limit",
        ConnectionLimit => "connection_limit",
    }
}

impl From<Reason> for ReasonCode {
    fn from(reason: Reason) -> Self {
        match reason {
            Reason::UnknownCaller => Self::UnknownCaller,
            Reason::PolicyUnavailable => Self::PolicyUnavailable,
            Reason::UnknownOperation => Self::UnknownOperation,
            Reason::OperationNotGranted => Self::OperationNotGranted,
            Reason::OperationDenied => Self::OperationDenied,
            Reason::OperationUnavailable => Self::OperationUnavailable,
            // The field is not recorded.
            Reason::InvalidRequest(_) => Self::InvalidRequest,
            Reason::DeniedByRule => Self::DeniedByRule,
            Reason::NoMatchingRule => Self::NoMatchingRule,
            Reason::Unsupported => Self::Unsupported,
            Reason::PermissionRequired => Self::PermissionRequired,
            Reason::PolicyChanged => Self::PolicyChanged,
            Reason::GrantExpired => Self::GrantExpired,
            Reason::GrantMismatch => Self::GrantMismatch,
        }
    }
}

/// The provider error code of a record.
pub fn error_code(error: MailError) -> &'static str {
    match error {
        MailError::UnknownMailbox => "unknown_mailbox",
        MailError::UnknownMessage => "unknown_message",
        MailError::Unsupported => "unsupported",
        MailError::PermissionRequired => "permission_required",
        MailError::Unavailable => "unavailable",
        MailError::ProviderFailure => "provider_failure",
    }
}

/// Who a record is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actor {
    /// The connection with this ordinal: `local-<n>`.
    Local(u64),
    /// The owner's interface.
    Owner,
    /// The service itself.
    Service,
    /// The client of this name, at the remote endpoint: `remote-<name>`.
    Remote(ClientName),
}

impl fmt::Display for Actor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Local(n) => write!(f, "local-{n}"),
            Self::Owner => f.write_str("owner"),
            Self::Service => f.write_str("service"),
            Self::Remote(name) => write!(f, "remote-{name}"),
        }
    }
}

/// One record, without its sequence number and time, which the log gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// What happened.
    pub event: Event,
    /// Who it is about.
    pub caller: Actor,
    /// The operation.
    pub tool: Option<Tool>,
    /// What was decided.
    pub decision: Option<DecisionCode>,
    /// Why.
    pub reason: ReasonCode,
    /// What came of it.
    pub outcome: Option<OutcomeCode>,
    /// The provider's error.
    pub error: Option<MailError>,
    /// The owner's rule that decided.
    pub rule: Option<RuleId>,
    /// The policy revision that decided.
    pub revision: Option<PolicyRevision>,
    /// The waiting request.
    pub approval: Option<ApprovalId>,
    /// How many, on a counted event alone: the one record that has a fourteenth member.
    pub count: Option<u64>,
}

impl Record {
    /// A record with nothing but what every record has.
    #[must_use]
    pub fn new(event: Event, caller: Actor, reason: ReasonCode) -> Self {
        Self {
            event,
            caller,
            tool: None,
            decision: None,
            reason,
            outcome: None,
            error: None,
            rule: None,
            revision: None,
            approval: None,
            count: None,
        }
    }

    /// The line, with its line feed: thirteen members in the contract's order, and `count`
    /// after them on a counted event.
    pub fn line(&self, seq: u64, unix_seconds: u64) -> String {
        fn text(out: &mut String, name: &str, value: Option<&dyn fmt::Display>) {
            // Every value is of a grammar that needs no escaping. Writing to a `String`
            // cannot fail.
            let _ = match value {
                Some(value) => write!(out, r#","{name}":"{value}""#),
                None => write!(out, r#","{name}":null"#),
            };
        }
        fn shown<T: fmt::Display>(value: &Option<T>) -> Option<&dyn fmt::Display> {
            value.as_ref().map(|v| v as &dyn fmt::Display)
        }
        let mut out = format!(r#"{{"v":1,"seq":{seq}"#);
        text(&mut out, "time", Some(&timestamp(unix_seconds)));
        text(&mut out, "event", Some(&self.event.name()));
        text(&mut out, "caller", Some(&self.caller));
        text(&mut out, "tool", shown(&self.tool.map(Tool::name)));
        text(
            &mut out,
            "decision",
            shown(&self.decision.map(DecisionCode::name)),
        );
        text(&mut out, "reason", Some(&self.reason.name()));
        text(
            &mut out,
            "outcome",
            shown(&self.outcome.map(OutcomeCode::name)),
        );
        text(&mut out, "error", shown(&self.error.map(error_code)));
        text(&mut out, "rule", shown(&self.rule));
        let _ = match self.revision {
            Some(revision) => write!(out, r#","revision":{revision}"#),
            None => write!(out, r#","revision":null"#),
        };
        text(&mut out, "approval", shown(&self.approval));
        if let Some(count) = self.count {
            let _ = write!(out, r#","count":{count}"#);
        }
        out.push_str("}\n");
        out
    }
}

/// `YYYY-MM-DDTHH:MM:SSZ`, UTC, of seconds since 1970.
pub fn timestamp(unix_seconds: u64) -> String {
    let (days, seconds) = (unix_seconds / 86_400, unix_seconds % 86_400);
    // Days to a civil date, by whole 400-year eras counted from 0000-03-01, so that the leap
    // day is the last of its year.
    let shifted = days + 719_468;
    let (era, day_of_era) = (shifted / 146_097, shifted % 146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = era * 400 + year_of_era + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds / 3_600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// The seconds since 1970 of a time written as [`timestamp`] writes it; `None` for any other
/// text, a date or an hour there is none of, a year before 1970 and a year of more than four
/// digits among them.
pub(crate) fn unix_of(text: &str) -> Option<u64> {
    let bytes = text.as_bytes();
    if bytes.len() != 20 {
        return None;
    }
    let number = |from: usize, to: usize| {
        bytes[from..to].iter().try_fold(0_u64, |value, byte| {
            byte.is_ascii_digit()
                .then(|| value * 10 + u64::from(byte - b'0'))
        })
    };
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    // A civil date to days, the reverse of the way `timestamp` takes.
    let year_from_march = year.checked_sub(u64::from(month <= 2))?;
    let (era, year_of_era) = (year_from_march / 400, year_from_march % 400);
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day.checked_sub(1)?;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = (era * 146_097 + day_of_era).checked_sub(719_468)?;
    let seconds = days * 86_400 + hour * 3_600 + minute * 60 + second;
    // Whatever was out of range comes back written another way.
    (timestamp(seconds) == text).then_some(seconds)
}

/// A record could not be written. `first` is true for the one that found it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteError {
    /// Whether this is the first failure.
    pub first: bool,
}

struct Writer<W> {
    out: W,
    /// The number of the last record written.
    seq: u64,
}

/// An append-only log over a writer. Once a write fails, nothing more is written.
pub struct AuditLog<W> {
    writer: Mutex<Writer<W>>,
    failed: AtomicBool,
}

/// A writer for a log whose file is chosen at run time.
pub type AnyWriter = Box<dyn Write + Send>;

impl<W: Write> AuditLog<W> {
    /// A log that appends to `out`.
    #[must_use]
    pub fn new(out: W) -> Self {
        Self {
            writer: Mutex::new(Writer { out, seq: 0 }),
            failed: AtomicBool::new(false),
        }
    }

    /// Whether a record could not be written.
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }

    /// Holds the log, so that a change and its record are not separated by another record.
    pub fn hold(&self) -> Held<'_, W> {
        // A thread that panicked while holding it left at worst a partial line, and then the
        // failed flag is what matters.
        let writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        Held { log: self, writer }
    }

    /// Writes one record, whole, and hands it to the operating system.
    pub fn write(&self, record: &Record, clock: &dyn Clock) -> Result<(), WriteError> {
        self.hold().write(record, clock)
    }
}

/// The log, held.
pub struct Held<'a, W> {
    log: &'a AuditLog<W>,
    writer: MutexGuard<'a, Writer<W>>,
}

impl<W: Write> Held<'_, W> {
    /// As [`AuditLog::write`].
    pub fn write(&mut self, record: &Record, clock: &dyn Clock) -> Result<(), WriteError> {
        if self.log.failed() {
            return Err(WriteError { first: false });
        }
        let seq = self.writer.seq + 1;
        let line = record.line(seq, clock.unix_seconds());
        let written: io::Result<()> = self
            .writer
            .out
            .write_all(line.as_bytes())
            .and_then(|()| self.writer.out.flush());
        if written.is_err() {
            self.log.failed.store(true, Ordering::SeqCst);
            return Err(WriteError { first: true });
        }
        self.writer.seq = seq;
        Ok(())
    }
}

impl<W> fmt::Debug for AuditLog<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditLog(..)")
    }
}

impl<W> fmt::Debug for Held<'_, W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Held(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::{timestamp, unix_of};

    #[test]
    fn times_are_utc_civil_times() {
        for (seconds, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (951_868_800, "2000-03-01T00:00:00Z"),
            (1_798_761_599, "2026-12-31T23:59:59Z"),
            (1_798_761_600, "2027-01-01T00:00:00Z"),
            (4_107_542_399, "2100-02-28T23:59:59Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
        ] {
            assert_eq!(timestamp(seconds), text, "{seconds}");
            assert_eq!(unix_of(text), Some(seconds), "{text}");
        }
    }

    #[test]
    fn only_a_time_as_written_is_read() {
        for text in [
            "1969-12-31T23:59:59Z",
            "0000-01-01T00:00:00Z",
            "2027-02-29T00:00:00Z",
            "2027-13-01T00:00:00Z",
            "2027-01-00T00:00:00Z",
            "2027-01-01T24:00:00Z",
            "2027-01-01T00:00:60Z",
            "2027-01-01 00:00:00Z",
            "+027-01-01T00:00:00Z",
            "10000-01-01T00:00:00Z",
            "",
        ] {
            assert_eq!(unix_of(text), None, "{text}");
        }
    }

    #[test]
    fn every_day_to_the_last_year_of_four_digits_is_read_back() {
        for day in 0..2_932_897 {
            let seconds = day * 86_400 + 86_399;
            assert_eq!(unix_of(&timestamp(seconds)), Some(seconds), "{seconds}");
        }
        assert_eq!(unix_of(&timestamp(2_932_897 * 86_400)), None);
    }
}
