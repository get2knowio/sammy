//! A point on a clock the host chooses. The core never asks what time it is: it is told.

/// A count of milliseconds on the host's clock. The core compares and adds, and nothing else.
///
/// A moment is made from milliseconds (CF-26):
///
/// ```
/// use sammy_core::Moment;
///
/// let moment: Moment = Moment::from_millis(5);
/// ```
///
/// A bare number is not one:
///
/// ```compile_fail,E0308
/// use sammy_core::Moment;
///
/// let moment: Moment = 5;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment(u64);

impl Moment {
    /// The moment `millis` milliseconds after the clock's origin.
    pub const fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    /// The milliseconds since the clock's origin.
    pub const fn as_millis(self) -> u64 {
        self.0
    }
}
