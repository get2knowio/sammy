//! What the engine answers, why, and what a caller may be told.

use std::fmt;

use crate::device::DeviceId;
use crate::engine::{PendingApproval, Permit};
use crate::mail::Field;
use crate::policy::{PolicyRevision, RuleId};

/// The answer to a call. There are exactly three.
pub enum Decision {
    /// Dispatchable once, while the policy stays in force.
    Allow(Permit),
    /// The owner must approve. Nothing in this crate executes it.
    Ask(PendingApproval),
    /// Refused.
    Deny(Denial),
}

impl fmt::Debug for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Allow(permit) => f.debug_tuple("Allow").field(permit).finish(),
            Self::Ask(pending) => f.debug_tuple("Ask").field(pending).finish(),
            Self::Deny(denial) => f.debug_tuple("Deny").field(denial).finish(),
        }
    }
}

/// A refusal, with the reason the device records.
#[derive(Debug, PartialEq, Eq)]
pub struct Denial {
    reason: Reason,
    provenance: Provenance,
}

impl Denial {
    pub(crate) fn new(reason: Reason, provenance: Provenance) -> Self {
        Self { reason, provenance }
    }

    /// Why. For the device's records, never for the caller.
    pub fn reason(&self) -> Reason {
        self.reason
    }

    /// Where the decision came from.
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// What the caller may be told.
    pub fn disclosure(&self) -> Disclosure {
        self.reason.disclosure()
    }
}

impl fmt::Display for Denial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "denied: {}", self.reason)
    }
}

/// Which device decided, under which policy revision and by which rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    device: DeviceId,
    revision: Option<PolicyRevision>,
    rule: Option<RuleId>,
}

impl Provenance {
    pub(crate) fn new(
        device: DeviceId,
        revision: Option<PolicyRevision>,
        rule: Option<RuleId>,
    ) -> Self {
        Self {
            device,
            revision,
            rule,
        }
    }

    /// The deciding device.
    pub fn device(&self) -> &DeviceId {
        &self.device
    }

    /// The policy revision. `None` when no policy was consulted: the caller was not verified,
    /// or no policy was in force.
    pub fn revision(&self) -> Option<PolicyRevision> {
        self.revision
    }

    /// The rule that decided, where one did.
    pub fn rule(&self) -> Option<&RuleId> {
        self.rule.as_ref()
    }
}

/// Why a call was refused. A closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The connection did not verify the caller.
    UnknownCaller,
    /// No valid policy is in force.
    PolicyUnavailable,
    /// The operation name is not one of the closed set.
    UnknownOperation,
    /// No rule allows or asks for the operation.
    OperationNotGranted,
    /// A rule denies the whole operation.
    OperationDenied,
    /// The operation has no request contract.
    OperationUnavailable,
    /// The arguments fail the contract at this field.
    InvalidRequest(Field),
    /// A deny rule matched the request.
    DeniedByRule,
    /// No rule matched the request.
    NoMatchingRule,
    /// The provider cannot perform the operation.
    Unsupported,
    /// The operating system does not permit it.
    PermissionRequired,
    /// The policy changed between the decision and the dispatch.
    PolicyChanged,
    /// A grant was presented at or after its expiry.
    GrantExpired,
    /// A grant was presented with a call other than the one it is bound to.
    GrantMismatch,
}

impl Reason {
    /// A fixed code. An invalid request's field is given by [`Reason::disclosure`].
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownCaller => "unknown_caller",
            Self::PolicyUnavailable => "policy_unavailable",
            Self::UnknownOperation => "unknown_operation",
            Self::OperationNotGranted => "operation_not_granted",
            Self::OperationDenied => "operation_denied",
            Self::OperationUnavailable => "operation_unavailable",
            Self::InvalidRequest(_) => "invalid_request",
            Self::DeniedByRule => "denied_by_rule",
            Self::NoMatchingRule => "no_matching_rule",
            Self::Unsupported => "unsupported",
            Self::PermissionRequired => "permission_required",
            Self::PolicyChanged => "policy_changed",
            Self::GrantExpired => "grant_expired",
            Self::GrantMismatch => "grant_mismatch",
        }
    }

    /// The one mapping from a reason to what a caller may be told.
    pub fn disclosure(&self) -> Disclosure {
        match self {
            Self::UnknownCaller
            | Self::PolicyUnavailable
            | Self::UnknownOperation
            | Self::OperationNotGranted
            | Self::OperationDenied
            | Self::OperationUnavailable => Disclosure::NoSuchOperation,
            Self::InvalidRequest(field) => Disclosure::InvalidRequest(*field),
            Self::DeniedByRule
            | Self::NoMatchingRule
            | Self::PolicyChanged
            | Self::GrantExpired
            | Self::GrantMismatch => Disclosure::Denied,
            Self::Unsupported => Disclosure::Unsupported,
            Self::PermissionRequired => Disclosure::PermissionRequired,
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRequest(field) => write!(f, "{}({field})", self.code()),
            _ => f.write_str(self.code()),
        }
    }
}

/// What a caller may be told. It carries no reason, rule, revision or mailbox name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disclosure {
    /// Reply as for an operation that does not exist.
    NoSuchOperation,
    /// An invalid request, naming one field.
    InvalidRequest(Field),
    /// Denied.
    Denied,
    /// Unsupported.
    Unsupported,
    /// A native permission is required.
    PermissionRequired,
}

impl fmt::Display for Disclosure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchOperation => f.write_str("no_such_operation"),
            Self::InvalidRequest(field) => write!(f, "invalid_request({field})"),
            Self::Denied => f.write_str("denied"),
            Self::Unsupported => f.write_str("unsupported"),
            Self::PermissionRequired => f.write_str("permission_required"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Disclosure, Reason};
    use crate::mail::Field;

    #[test]
    fn every_reason_has_one_code_and_one_disclosure() {
        use Disclosure as D;
        use Reason as R;
        let table = [
            (R::UnknownCaller, "unknown_caller", D::NoSuchOperation),
            (
                R::PolicyUnavailable,
                "policy_unavailable",
                D::NoSuchOperation,
            ),
            (R::UnknownOperation, "unknown_operation", D::NoSuchOperation),
            (
                R::OperationNotGranted,
                "operation_not_granted",
                D::NoSuchOperation,
            ),
            (R::OperationDenied, "operation_denied", D::NoSuchOperation),
            (
                R::OperationUnavailable,
                "operation_unavailable",
                D::NoSuchOperation,
            ),
            (
                R::InvalidRequest(Field::Limit),
                "invalid_request",
                D::InvalidRequest(Field::Limit),
            ),
            (R::DeniedByRule, "denied_by_rule", D::Denied),
            (R::NoMatchingRule, "no_matching_rule", D::Denied),
            (R::Unsupported, "unsupported", D::Unsupported),
            (
                R::PermissionRequired,
                "permission_required",
                D::PermissionRequired,
            ),
            (R::PolicyChanged, "policy_changed", D::Denied),
            (R::GrantExpired, "grant_expired", D::Denied),
            (R::GrantMismatch, "grant_mismatch", D::Denied),
        ];
        for (reason, code, disclosure) in table {
            assert_eq!(reason.code(), code);
            assert_eq!(reason.disclosure(), disclosure, "{code}");
        }
        assert_eq!(
            R::InvalidRequest(Field::UnknownField).to_string(),
            "invalid_request(unknown_field)"
        );
        assert_eq!(
            D::InvalidRequest(Field::Limit).to_string(),
            "invalid_request(limit)"
        );
    }
}
