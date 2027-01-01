//! The owner's policy: unvalidated drafts, the validated [`Policy`] and every way a draft is
//! refused.
//!
//! [`Policy::new`] is the only way to obtain a [`Policy`], so wherever a policy comes from the
//! engine can only be given a valid one. A draft becomes a policy by being checked:
//!
//! ```
//! use sammy_core::policy::{Policy, PolicyDraft};
//!
//! let draft = PolicyDraft {
//!     revision: 1,
//!     profile: "local".to_owned(),
//!     bindings: Vec::new(),
//!     rules: Vec::new(),
//!     remote_rules: Vec::new(),
//!     owner_scope: None,
//! };
//! let policy = Policy::new(draft);
//! assert!(policy.is_ok());
//! ```

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;
use std::num::NonZeroU64;

use crate::caller::Profile;
use crate::grammar::is_name;
use crate::mail::MailboxAlias;
use crate::operation::Operation;
use crate::scope::{Marker, MarkerKind, OwnerScope, OwnerScopeDraft};

const MAX_BINDINGS: usize = 64;
const MAX_RULES: usize = 256;
const MAX_RULE_ID: usize = 64;
const MAX_TARGET: usize = 256;
const MAX_NOTE: usize = 256;

/// A policy as it was written, not yet checked.
#[derive(Clone)]
pub struct PolicyDraft {
    /// The owner advances this with every change.
    pub revision: u64,
    /// Which callers the policy applies to.
    pub profile: String,
    /// The declared mailbox aliases.
    pub bindings: Vec<BindingDraft>,
    /// The rules for local callers.
    pub rules: Vec<RuleDraft>,
    /// The rules for remote callers. None grants a remote caller anything.
    pub remote_rules: Vec<RuleDraft>,
    /// The owner scope: the marker an item must carry to be seen at all. None limits nothing.
    pub owner_scope: Option<OwnerScopeDraft>,
}

/// A mailbox alias binding as written.
#[derive(Clone)]
pub struct BindingDraft {
    /// The owner's name for the mailbox.
    pub alias: String,
    /// Opaque to the engine.
    pub account: String,
    /// Opaque to the engine.
    pub mailbox: String,
}

/// A rule as written.
#[derive(Clone)]
pub struct RuleDraft {
    /// Unique within the policy.
    pub id: String,
    /// An operation name.
    pub operation: String,
    /// `allow`, `ask` or `deny`.
    pub effect: String,
    /// The aliases the rule covers.
    pub mailboxes: Option<Vec<String>>,
    /// The owner's comment. Never used in a decision.
    pub note: Option<String>,
}

macro_rules! redacted_debug {
    ($($type:ident),+) => {$(
        impl fmt::Debug for $type {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($type), "(<redacted>)"))
            }
        }
    )+};
}

redacted_debug!(PolicyDraft, BindingDraft, RuleDraft, Binding);

/// A valid policy.
///
/// Holding one authorizes nothing: only an engine built by the host applies it. It cannot be
/// built by a struct literal, so no policy skips [`Policy::new`].
///
/// The permitted program checks a draft:
///
/// ```
/// use sammy_core::policy::{Policy, PolicyDraft};
///
/// fn build(draft: PolicyDraft, checked: Policy) -> Option<Policy> {
///     Policy::new(draft).ok()
/// }
/// ```
///
/// Writing the fields directly does not compile:
///
/// ```compile_fail,E0451
/// use sammy_core::policy::{Policy, PolicyDraft};
///
/// fn build(draft: PolicyDraft, checked: Policy) -> Option<Policy> {
///     Some(Policy { revision: checked.revision(), ..checked })
/// }
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Policy {
    revision: PolicyRevision,
    profile: Profile,
    bindings: Vec<Binding>,
    rules: Vec<Rule>,
    remote_rules: Vec<Rule>,
    owner_scope: Option<OwnerScope>,
}

impl Policy {
    /// Checks the draft. The first defect in the documented order is the error, and nothing of
    /// a refused draft takes effect.
    pub fn new(draft: PolicyDraft) -> Result<Self, PolicyError> {
        let document = |defect| PolicyError {
            defect,
            at: Location::Document,
        };
        let revision = NonZeroU64::new(draft.revision)
            .map(PolicyRevision)
            .ok_or(document(PolicyDefect::RevisionZero))?;
        if draft.profile != "local" {
            return Err(document(PolicyDefect::UnknownProfile));
        }
        if draft.bindings.len() > MAX_BINDINGS {
            return Err(document(PolicyDefect::TooManyBindings));
        }
        if draft.rules.len().saturating_add(draft.remote_rules.len()) > MAX_RULES {
            return Err(document(PolicyDefect::TooManyRules));
        }
        let owner_scope = draft.owner_scope.map(checked_owner_scope).transpose()?;

        let mut bindings: Vec<Binding> = Vec::with_capacity(draft.bindings.len());
        let mut aliases = BTreeSet::new();
        for (index, binding) in draft.bindings.into_iter().enumerate() {
            let at = |defect| PolicyError {
                defect,
                at: Location::Binding(index),
            };
            let alias = MailboxAlias::parse(&binding.alias).ok_or(at(PolicyDefect::BadAlias))?;
            if !is_target(&binding.account) || !is_target(&binding.mailbox) {
                return Err(at(PolicyDefect::BadBindingTarget));
            }
            if !aliases.insert(binding.alias) {
                return Err(at(PolicyDefect::DuplicateAlias));
            }
            let binding = Binding {
                alias,
                account: binding.account,
                mailbox: binding.mailbox,
            };
            // Rules match by alias, so a second name for one mailbox would escape a deny
            // written for the first.
            if bindings.iter().any(|earlier| binding.same_target(earlier)) {
                return Err(at(PolicyDefect::DuplicateTarget));
            }
            // A scope that is a container is where items are kept: a binding anywhere else
            // could never serve anything.
            if owner_scope.as_ref().is_some_and(|scope| {
                scope.kind() == MarkerKind::Container && binding.mailbox != scope.marker().as_str()
            }) {
                return Err(at(PolicyDefect::BindingOutsideOwnerScope));
            }
            bindings.push(binding);
        }

        let local = draft.rules.len();
        let written = draft.rules.into_iter().chain(draft.remote_rules);
        let mut rules: Vec<Rule> = Vec::new();
        for (index, rule) in written.enumerate() {
            let at = |defect| PolicyError {
                defect,
                at: Location::Rule(index),
            };
            if !is_name(&rule.id, MAX_RULE_ID) {
                return Err(at(PolicyDefect::BadRuleId));
            }
            if rules.iter().any(|earlier| earlier.id.0 == rule.id) {
                return Err(at(PolicyDefect::DuplicateRuleId));
            }
            let operation =
                Operation::parse(&rule.operation).ok_or(at(PolicyDefect::UnknownOperation))?;
            let effect = Effect::parse(&rule.effect).ok_or(at(PolicyDefect::UnknownEffect))?;
            let mailboxes = scope(operation, effect, rule.mailboxes, &aliases).map_err(at)?;
            let bad_note = |note: &String| {
                note.chars().count() > MAX_NOTE || note.chars().any(char::is_control)
            };
            if rule.note.as_ref().is_some_and(bad_note) {
                return Err(at(PolicyDefect::BadNote));
            }
            rules.push(Rule {
                id: RuleId(rule.id),
                operation,
                effect,
                mailboxes,
                note: rule.note,
            });
        }

        let remote_rules = rules.split_off(local);

        Ok(Self {
            revision,
            profile: Profile::Local,
            bindings,
            rules,
            remote_rules,
            owner_scope,
        })
    }

    /// The revision.
    pub fn revision(&self) -> PolicyRevision {
        self.revision
    }

    /// The profile the policy applies to.
    pub fn profile(&self) -> Profile {
        self.profile
    }

    /// The declared bindings, which are the owner's configuration for providers.
    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    /// The rules for local callers, in the order they were written.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// The rules for remote callers, in the order they were written.
    pub fn remote_rules(&self) -> &[Rule] {
        &self.remote_rules
    }

    /// The owner scope; `None` limits nothing. It applies to every rule and every caller.
    pub fn owner_scope(&self) -> Option<&OwnerScope> {
        self.owner_scope.as_ref()
    }
}

impl fmt::Debug for Policy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Policy")
            .field("revision", &self.revision)
            .field("rules", &self.rules.len())
            .field("remote_rules", &self.remote_rules.len())
            .finish_non_exhaustive()
    }
}

fn checked_owner_scope(draft: OwnerScopeDraft) -> Result<OwnerScope, PolicyError> {
    let at = |defect| PolicyError {
        defect,
        at: Location::OwnerScope,
    };
    let kind = MarkerKind::parse(&draft.kind).ok_or(at(PolicyDefect::BadOwnerScopeKind))?;
    let marker = Marker::parse(draft.marker).ok_or(at(PolicyDefect::BadOwnerScopeMarker))?;
    Ok(OwnerScope::new(kind, marker))
}

/// An account or mailbox name: opaque, but bounded and printable.
fn is_target(text: &str) -> bool {
    (1..=MAX_TARGET).contains(&text.chars().count()) && !text.chars().any(char::is_control)
}

/// The alias scope of a rule. Only `mail.search` takes one, and a rule that allows or asks
/// for it must name its aliases.
fn scope(
    operation: Operation,
    effect: Effect,
    written: Option<Vec<String>>,
    declared: &BTreeSet<String>,
) -> Result<Option<Vec<MailboxAlias>>, PolicyDefect> {
    let Some(written) = written else {
        return match (operation, effect) {
            (Operation::MailSearch, Effect::Allow | Effect::Ask) => {
                Err(PolicyDefect::ScopeRequired)
            }
            _ => Ok(None),
        };
    };
    if operation != Operation::MailSearch {
        return Err(PolicyDefect::ScopeNotApplicable);
    }
    if written.is_empty() {
        return Err(PolicyDefect::EmptyScope);
    }
    let aliases = written
        .iter()
        .map(|text| MailboxAlias::parse(text).ok_or(PolicyDefect::BadScopeAlias))
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = BTreeSet::new();
    if !written.iter().all(|text| seen.insert(text)) {
        return Err(PolicyDefect::DuplicateScopeAlias);
    }
    if !written.iter().all(|text| declared.contains(text)) {
        return Err(PolicyDefect::UndeclaredAlias);
    }
    Ok(Some(aliases))
}

/// A policy revision: a positive whole number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PolicyRevision(NonZeroU64);

impl fmt::Display for PolicyRevision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A rule's identifier: a name the owner wrote, which may appear in records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleId(String);

impl fmt::Display for RuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a rule does when it matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Allow.
    Allow,
    /// Ask the owner each time.
    Ask,
    /// Deny.
    Deny,
}

impl Effect {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "allow" => Some(Self::Allow),
            "ask" => Some(Self::Ask),
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }
}

impl fmt::Display for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Deny => "deny",
        })
    }
}

/// A valid rule.
#[derive(Clone, PartialEq, Eq)]
pub struct Rule {
    id: RuleId,
    operation: Operation,
    effect: Effect,
    mailboxes: Option<Vec<MailboxAlias>>,
    note: Option<String>,
}

impl Rule {
    /// The identifier.
    pub fn id(&self) -> &RuleId {
        &self.id
    }

    /// The operation.
    pub fn operation(&self) -> Operation {
        self.operation
    }

    /// The effect.
    pub fn effect(&self) -> Effect {
        self.effect
    }

    /// The aliases covered; `None` covers the whole operation.
    pub fn mailboxes(&self) -> Option<&[MailboxAlias]> {
        self.mailboxes.as_deref()
    }

    /// The owner's comment.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
}

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rule")
            .field("id", &self.id)
            .field("operation", &self.operation)
            .field("effect", &self.effect)
            .finish_non_exhaustive()
    }
}

/// An alias with the account and mailbox the owner bound it to.
#[derive(Clone, PartialEq, Eq)]
pub struct Binding {
    alias: MailboxAlias,
    account: String,
    mailbox: String,
}

impl Binding {
    /// The alias.
    pub fn alias(&self) -> &MailboxAlias {
        &self.alias
    }

    /// The account, in the form the provider understands.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The mailbox, in the form the provider understands.
    pub fn mailbox(&self) -> &str {
        &self.mailbox
    }

    /// Whether both name the same account and mailbox, character for character. Two spellings
    /// of one mailbox are not recognised: only an adapter knows what its text means.
    fn same_target(&self, other: &Self) -> bool {
        self.account == other.account && self.mailbox == other.mailbox
    }
}

/// Why a draft was refused, and where. It repeats no text of the draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PolicyError {
    /// The defect.
    pub defect: PolicyDefect,
    /// Where it is.
    pub at: Location,
}

impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid policy: {} at {}", self.defect, self.at)
    }
}

impl Error for PolicyError {}

/// Where a defect is. Indexes count from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    /// The policy as a whole.
    Document,
    /// The binding at this index.
    Binding(usize),
    /// The rule at this index, counting the local rules and then the remote ones.
    Rule(usize),
    /// The owner scope.
    OwnerScope,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Document => f.write_str("the document"),
            Self::Binding(index) => write!(f, "binding {index}"),
            Self::Rule(index) => write!(f, "rule {index}"),
            Self::OwnerScope => f.write_str("the owner scope"),
        }
    }
}

/// Every way a draft can be wrong. Each says where in the order of checks it is when that is
/// not its place in this list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyDefect {
    /// The revision is 0.
    RevisionZero,
    /// The profile is not `local`.
    UnknownProfile,
    /// More than 64 bindings.
    TooManyBindings,
    /// More than 256 rules.
    TooManyRules,
    /// A binding's alias is not an alias.
    BadAlias,
    /// An account or mailbox is empty, too long or has a control character.
    BadBindingTarget,
    /// An alias is declared twice.
    DuplicateAlias,
    /// Two aliases are bound to the same account and mailbox.
    DuplicateTarget,
    /// A rule identifier is not well formed.
    BadRuleId,
    /// Two rules share an identifier.
    DuplicateRuleId,
    /// The operation is not one of the three.
    UnknownOperation,
    /// The effect is not one of the three.
    UnknownEffect,
    /// `allow` or `ask` on `mail.search` without `mailboxes`.
    ScopeRequired,
    /// `mailboxes` on `mail.read` or `mail.send`.
    ScopeNotApplicable,
    /// `mailboxes` is empty.
    EmptyScope,
    /// An entry of `mailboxes` is not an alias.
    BadScopeAlias,
    /// An entry of `mailboxes` repeats.
    DuplicateScopeAlias,
    /// An entry of `mailboxes` is not declared.
    UndeclaredAlias,
    /// The note is too long or has a control character.
    BadNote,
    /// The owner scope's kind is neither `container` nor `mark`. Checked before the bindings.
    BadOwnerScopeKind,
    /// The owner scope's marker is empty, too long or has a control character. Checked before
    /// the bindings.
    BadOwnerScopeMarker,
    /// A container scope, and a binding to something else. Checked with each binding.
    BindingOutsideOwnerScope,
}

impl fmt::Display for PolicyDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::RevisionZero => "revision_zero",
            Self::UnknownProfile => "unknown_profile",
            Self::TooManyBindings => "too_many_bindings",
            Self::TooManyRules => "too_many_rules",
            Self::BadAlias => "bad_alias",
            Self::BadBindingTarget => "bad_binding_target",
            Self::DuplicateAlias => "duplicate_alias",
            Self::DuplicateTarget => "duplicate_target",
            Self::BadRuleId => "bad_rule_id",
            Self::DuplicateRuleId => "duplicate_rule_id",
            Self::UnknownOperation => "unknown_operation",
            Self::UnknownEffect => "unknown_effect",
            Self::ScopeRequired => "scope_required",
            Self::ScopeNotApplicable => "scope_not_applicable",
            Self::EmptyScope => "empty_scope",
            Self::BadScopeAlias => "bad_scope_alias",
            Self::DuplicateScopeAlias => "duplicate_scope_alias",
            Self::UndeclaredAlias => "undeclared_alias",
            Self::BadNote => "bad_note",
            Self::BadOwnerScopeKind => "bad_owner_scope_kind",
            Self::BadOwnerScopeMarker => "bad_owner_scope_marker",
            Self::BindingOutsideOwnerScope => "binding_outside_owner_scope",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BindingDraft, Location, Policy, PolicyDefect, PolicyDraft, PolicyError, RuleDraft,
    };

    fn binding(alias: &str, account: &str, mailbox: &str) -> BindingDraft {
        BindingDraft {
            alias: alias.to_owned(),
            account: account.to_owned(),
            mailbox: mailbox.to_owned(),
        }
    }

    fn rule(id: &str, operation: &str, effect: &str, scope: Option<&[&str]>) -> RuleDraft {
        RuleDraft {
            id: id.to_owned(),
            operation: operation.to_owned(),
            effect: effect.to_owned(),
            mailboxes: scope.map(|s| s.iter().map(|a| (*a).to_owned()).collect()),
            note: None,
        }
    }

    fn valid() -> PolicyDraft {
        PolicyDraft {
            revision: 1,
            profile: "local".to_owned(),
            bindings: vec![
                binding("personal-inbox", "personal", "INBOX"),
                binding("work-inbox", "work", "INBOX"),
            ],
            rules: vec![
                rule("a", "mail.search", "allow", Some(&["personal-inbox"])),
                rule("b", "mail.read", "ask", None),
                rule("c", "mail.send", "deny", None),
            ],
            remote_rules: Vec::new(),
            owner_scope: None,
        }
    }

    fn bindings(count: usize) -> Vec<BindingDraft> {
        (0..count)
            .map(|i| binding(&format!("m{i}"), "personal", &format!("Box {i}")))
            .collect()
    }

    fn rules(count: usize) -> Vec<RuleDraft> {
        (0..count)
            .map(|i| rule(&format!("r{i}"), "mail.send", "deny", None))
            .collect()
    }

    fn refused(change: impl FnOnce(&mut PolicyDraft)) -> Option<PolicyError> {
        let mut draft = valid();
        change(&mut draft);
        Policy::new(draft).err()
    }

    fn set_rule(draft: &mut PolicyDraft, index: usize, value: RuleDraft) {
        if let Some(slot) = draft.rules.get_mut(index) {
            *slot = value;
        }
    }

    fn set_binding(draft: &mut PolicyDraft, index: usize, value: BindingDraft) {
        if let Some(slot) = draft.bindings.get_mut(index) {
            *slot = value;
        }
    }

    fn note(text: String) -> RuleDraft {
        RuleDraft {
            note: Some(text),
            ..rule("b", "mail.read", "ask", None)
        }
    }

    type Change = Box<dyn FnOnce(&mut PolicyDraft)>;

    #[test]
    fn every_defect_is_refused_at_its_location() {
        use Location::{Binding, Document, Rule};
        use PolicyDefect as D;
        let b0 = |b: BindingDraft| -> Change { Box::new(move |d| set_binding(d, 0, b)) };
        let r0 = |r: RuleDraft| -> Change { Box::new(move |d| set_rule(d, 0, r)) };
        let search = |effect, scope| r0(rule("a", "mail.search", effect, scope));
        let long = "x".repeat(257);
        let cases: Vec<(&str, Change, PolicyDefect, Location)> = vec![
            (
                "revision 0",
                Box::new(|d| d.revision = 0),
                D::RevisionZero,
                Document,
            ),
            (
                "profile",
                Box::new(|d| d.profile = "remote".to_owned()),
                D::UnknownProfile,
                Document,
            ),
            (
                "65 bindings",
                Box::new(|d| d.bindings = bindings(65)),
                D::TooManyBindings,
                Document,
            ),
            (
                "257 rules",
                Box::new(|d| d.rules = rules(257)),
                D::TooManyRules,
                Document,
            ),
            (
                "alias case",
                b0(binding("Inbox", "a", "b")),
                D::BadAlias,
                Binding(0),
            ),
            (
                "alias of 33",
                b0(binding(&"a".repeat(33), "a", "b")),
                D::BadAlias,
                Binding(0),
            ),
            (
                "empty account",
                b0(binding("personal-inbox", "", "INBOX")),
                D::BadBindingTarget,
                Binding(0),
            ),
            (
                "empty mailbox",
                b0(binding("personal-inbox", "personal", "")),
                D::BadBindingTarget,
                Binding(0),
            ),
            (
                "long account",
                b0(binding("personal-inbox", &long, "INBOX")),
                D::BadBindingTarget,
                Binding(0),
            ),
            (
                "control character in a mailbox",
                b0(binding("personal-inbox", "personal", "a\n")),
                D::BadBindingTarget,
                Binding(0),
            ),
            (
                "alias twice",
                Box::new(|d| d.bindings.push(binding("personal-inbox", "x", "y"))),
                D::DuplicateAlias,
                Binding(2),
            ),
            (
                "two aliases for one mailbox",
                Box::new(|d| d.bindings.push(binding("other", "personal", "INBOX"))),
                D::DuplicateTarget,
                Binding(2),
            ),
            (
                "alias twice before target twice",
                Box::new(|d| {
                    d.bindings
                        .push(binding("personal-inbox", "personal", "INBOX"));
                }),
                D::DuplicateAlias,
                Binding(2),
            ),
            (
                "rule id",
                r0(rule("A", "mail.send", "deny", None)),
                D::BadRuleId,
                Rule(0),
            ),
            (
                "rule id of 65",
                r0(rule(&"a".repeat(65), "mail.send", "deny", None)),
                D::BadRuleId,
                Rule(0),
            ),
            (
                "rule id twice",
                Box::new(|d| set_rule(d, 2, rule("a", "mail.send", "deny", None))),
                D::DuplicateRuleId,
                Rule(2),
            ),
            (
                "operation",
                r0(rule("a", "mail.delete", "deny", None)),
                D::UnknownOperation,
                Rule(0),
            ),
            (
                "effect",
                r0(rule("a", "mail.send", "Allow", None)),
                D::UnknownEffect,
                Rule(0),
            ),
            (
                "allow without scope",
                search("allow", None),
                D::ScopeRequired,
                Rule(0),
            ),
            (
                "ask without scope",
                search("ask", None),
                D::ScopeRequired,
                Rule(0),
            ),
            (
                "scope on read",
                r0(rule("a", "mail.read", "ask", Some(&["personal-inbox"]))),
                D::ScopeNotApplicable,
                Rule(0),
            ),
            (
                "scope on send",
                r0(rule("a", "mail.send", "deny", Some(&[]))),
                D::ScopeNotApplicable,
                Rule(0),
            ),
            (
                "empty scope",
                search("allow", Some(&[])),
                D::EmptyScope,
                Rule(0),
            ),
            (
                "empty deny scope",
                search("deny", Some(&[])),
                D::EmptyScope,
                Rule(0),
            ),
            (
                "scope alias",
                search("allow", Some(&["INBOX"])),
                D::BadScopeAlias,
                Rule(0),
            ),
            (
                "scope repeats",
                search("allow", Some(&["work-inbox", "work-inbox"])),
                D::DuplicateScopeAlias,
                Rule(0),
            ),
            (
                "undeclared alias",
                search("allow", Some(&["finance-inbox"])),
                D::UndeclaredAlias,
                Rule(0),
            ),
            (
                "long note",
                Box::new(move |d| set_rule(d, 1, note("é".repeat(257)))),
                D::BadNote,
                Rule(1),
            ),
            (
                "control character in a note",
                Box::new(|d| set_rule(d, 1, note("a\tb".to_owned()))),
                D::BadNote,
                Rule(1),
            ),
            // Simultaneous defects: the earlier check wins.
            (
                "revision before profile",
                Box::new(|d| {
                    d.revision = 0;
                    d.profile = String::new();
                }),
                D::RevisionZero,
                Document,
            ),
            (
                "a binding before a rule",
                Box::new(|d| {
                    set_rule(d, 0, rule("A", "mail.send", "deny", None));
                    set_binding(d, 1, binding("-", "a", "b"));
                }),
                D::BadAlias,
                Binding(1),
            ),
            (
                "operation before effect",
                r0(rule("a", "nothing", "maybe", None)),
                D::UnknownOperation,
                Rule(0),
            ),
        ];
        for (label, change, defect, at) in cases {
            assert_eq!(refused(change), Some(PolicyError { defect, at }), "{label}");
        }
    }

    #[test]
    fn valid_drafts_are_accepted() {
        let accepted = |change: Change| refused(change).is_none();
        assert!(accepted(Box::new(|_| {})));
        assert!(accepted(Box::new(|d| d.rules.clear())));
        // One account, two mailboxes. (`valid` has one mailbox name in two accounts.)
        assert!(accepted(Box::new(|d| d
            .bindings
            .push(binding("archive", "personal", "Archive")))));
        assert!(accepted(Box::new(|d| {
            d.bindings.clear();
            d.rules.clear();
        })));
        assert!(accepted(Box::new(|d| d.rules.push(rule(
            "d",
            "mail.search",
            "deny",
            Some(&["personal-inbox"])
        )))));
        assert!(accepted(Box::new(|d| d.rules.push(rule(
            "d",
            "mail.search",
            "deny",
            None
        )))));
        assert!(accepted(Box::new(|d| {
            d.bindings = bindings(64);
            d.rules = rules(256);
        })));
        assert!(accepted(Box::new(|d| {
            set_rule(d, 1, note("é".repeat(256)));
            d.revision = u64::MAX;
        })));
        // The longest texts, counted in characters.
        assert!(accepted(Box::new(|d| {
            let longest = "é".repeat(256);
            set_binding(d, 1, binding("work-inbox", &longest, &longest));
            set_rule(d, 2, rule(&"a".repeat(64), "mail.send", "deny", None));
        })));
    }

    /// The engine keeps earlier permits only for an *identical* policy, so equality has to see
    /// every part.
    #[test]
    fn policies_that_differ_in_any_part_are_not_equal() {
        let policy = |change: Change| {
            let mut draft = valid();
            change(&mut draft);
            Policy::new(draft).ok()
        };
        let same = policy(Box::new(|_| {}));
        assert!(same.is_some() && same == policy(Box::new(|_| {})));
        let changes: Vec<(&str, Change)> = vec![
            ("revision", Box::new(|d| d.revision = 2)),
            (
                "account",
                Box::new(|d| set_binding(d, 0, binding("personal-inbox", "x", "INBOX"))),
            ),
            (
                "mailbox",
                Box::new(|d| set_binding(d, 0, binding("personal-inbox", "personal", "x"))),
            ),
            ("order of bindings", Box::new(|d| d.bindings.reverse())),
            (
                "rule id",
                Box::new(|d| set_rule(d, 1, rule("x", "mail.read", "ask", None))),
            ),
            (
                "effect",
                Box::new(|d| set_rule(d, 1, rule("b", "mail.read", "deny", None))),
            ),
            (
                "scope",
                Box::new(|d| {
                    set_rule(
                        d,
                        0,
                        rule("a", "mail.search", "allow", Some(&["work-inbox"])),
                    );
                }),
            ),
            ("note", Box::new(|d| set_rule(d, 1, note("x".to_owned())))),
            ("order of rules", Box::new(|d| d.rules.reverse())),
        ];
        for (label, change) in changes {
            let changed = policy(change);
            assert!(changed.is_some(), "{label}");
            assert!(changed != same, "{label}");
        }
    }

    #[test]
    fn an_error_prints_its_defect_and_location_only() {
        let error = refused(|d| d.revision = 0).map(|e| e.to_string());
        assert_eq!(
            error.as_deref(),
            Some("invalid policy: revision_zero at the document")
        );
    }
}
