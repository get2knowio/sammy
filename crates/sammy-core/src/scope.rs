//! The owner scope (spec 015): the optional clause of a policy that names a *marker*, what a
//! provider says it saw on one item it returns, and which kinds of marker a provider can
//! apply.
//!
//! Nothing here interprets a marker. It is opaque text, bounded when a policy is built, and
//! compared character for character.

use std::fmt;

use crate::host::ProviderSupport;

const MAX_MARKER: usize = 256;

/// What a marker names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerKind {
    /// Where an item is kept.
    Container,
    /// Something attached to an item.
    Mark,
}

impl MarkerKind {
    /// The word a policy writes.
    pub fn code(self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Mark => "mark",
        }
    }

    pub(crate) fn parse(text: &str) -> Option<Self> {
        [Self::Container, Self::Mark]
            .into_iter()
            .find(|kind| kind.code() == text)
    }
}

/// The marker of a policy's scope: 1 to 256 characters and no control character, kept as the
/// owner wrote it. Only a checked policy holds one.
#[derive(Clone, PartialEq, Eq)]
pub struct Marker(String);

impl Marker {
    pub(crate) fn parse(text: String) -> Option<Self> {
        let bounded = (1..=MAX_MARKER).contains(&text.chars().count());
        (bounded && !text.chars().any(char::is_control)).then_some(Self(text))
    }

    /// The text, for the provider that applies it and for the owner.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Marker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Marker(..)")
    }
}

/// The scope in force: which kind of marker, and which marker. Only [`crate::Policy::new`]
/// builds one, and the engine hands it to a provider inside each authorization.
#[derive(Clone, PartialEq, Eq)]
pub struct OwnerScope {
    kind: MarkerKind,
    marker: Marker,
}

impl OwnerScope {
    pub(crate) fn new(kind: MarkerKind, marker: Marker) -> Self {
        Self { kind, marker }
    }

    /// The kind of the marker.
    pub fn kind(&self) -> MarkerKind {
        self.kind
    }

    /// The marker.
    pub fn marker(&self) -> &Marker {
        &self.marker
    }

    /// Whether the report is of this marker, of this kind, character for character.
    pub(crate) fn is_reported_by(&self, observed: Option<&Observed>) -> bool {
        observed.is_some_and(|seen| seen.kind == self.kind && seen.text == self.marker.0)
    }
}

impl fmt::Debug for OwnerScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OwnerScope(..)")
    }
}

/// The scope as a policy document wrote it, not yet checked.
#[derive(Clone)]
pub struct OwnerScopeDraft {
    /// `container` or `mark`.
    pub kind: String,
    /// The marker.
    pub marker: String,
}

impl fmt::Debug for OwnerScopeDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OwnerScopeDraft(<redacted>)")
    }
}

/// What a provider says it saw on one item it returns. It is a report: the engine can compare
/// it with the authorized scope and cannot tell whether it is true.
#[derive(Clone, PartialEq, Eq)]
pub struct Observed {
    kind: MarkerKind,
    text: String,
}

impl Observed {
    pub(crate) fn new(kind: MarkerKind, text: String) -> Self {
        Self { kind, text }
    }

    /// The kind of what was seen.
    pub fn kind(&self) -> MarkerKind {
        self.kind
    }

    /// The text that was seen.
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Debug for Observed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Observed(..)")
    }
}

/// How many items carry the marker in one bound container, as a provider counted them. The
/// core cannot check it: it is the provider's own number, and for the owner only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemCount(u64);

impl ItemCount {
    /// The number a provider counted.
    #[must_use]
    pub fn new(items: u64) -> Self {
        Self(items)
    }

    /// The number.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Which kinds of marker a provider can apply. A provider that says nothing applies neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkerSupport {
    /// Whether it can apply a container.
    pub container: ProviderSupport,
    /// Whether it can apply a mark.
    pub mark: ProviderSupport,
}

impl MarkerSupport {
    /// The support for one kind.
    pub fn support(self, kind: MarkerKind) -> ProviderSupport {
        match kind {
            MarkerKind::Container => self.container,
            MarkerKind::Mark => self.mark,
        }
    }
}

impl Default for MarkerSupport {
    fn default() -> Self {
        Self {
            container: ProviderSupport::Unsupported,
            mark: ProviderSupport::Unsupported,
        }
    }
}
