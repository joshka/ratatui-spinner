use core::time::Duration;

/// An immutable recipe for constructing a [`Spinner`](crate::Spinner).
///
/// Presets contain only static display data. A [`Spinner`](crate::Spinner) copies the recipe and
/// owns the changing animation phase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Preset {
    name: &'static str,
    frames: &'static [&'static str],
    interval: Duration,
}

impl Preset {
    /// Creates a preset from static frame data.
    ///
    /// # Panics
    ///
    /// Panics when `frames` is empty or `interval` is zero.
    #[must_use]
    pub const fn new(
        name: &'static str,
        frames: &'static [&'static str],
        interval: Duration,
    ) -> Self {
        assert!(
            !frames.is_empty(),
            "a spinner must contain at least one frame"
        );
        assert!(!interval.is_zero(), "a spinner interval must be non-zero");
        Self {
            name,
            frames,
            interval,
        }
    }

    /// Returns the preset's original display name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// Returns the preset's frames.
    #[must_use]
    pub const fn frames(self) -> &'static [&'static str] {
        self.frames
    }

    /// Returns the duration of each frame.
    #[must_use]
    pub const fn interval(self) -> Duration {
        self.interval
    }
}
