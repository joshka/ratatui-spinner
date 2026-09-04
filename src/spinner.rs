use core::time::Duration;

use ratatui_core::{buffer::Buffer, layout::Rect, style::Style, text::Line, widgets::Widget};

use crate::Preset;

/// A manually advanced spinner widget.
///
/// The spinner owns its current animation phase. Call [`advance`](Self::advance) with elapsed time
/// before rendering it as `&Spinner`. Rendering never reads a clock or changes the phase.
#[derive(Clone, Debug)]
pub struct Spinner<'a> {
    frames: &'a [&'a str],
    interval: Duration,
    frame_index: usize,
    elapsed_in_frame: Duration,
    running: bool,
    label: Option<Line<'a>>,
    style: Style,
    indicator_style: Style,
    min_frame_width: usize,
    max_frame_width: usize,
}

impl<'a> Spinner<'a> {
    /// Creates a running spinner from a built-in preset.
    #[must_use]
    pub fn new(preset: Preset) -> Self {
        Self::from_frames(preset.frames(), preset.interval())
    }

    /// Creates a running spinner from custom borrowed frames.
    ///
    /// # Panics
    ///
    /// Panics when `frames` is empty or `interval` is zero.
    #[must_use]
    pub fn from_frames(frames: &'a [&'a str], interval: Duration) -> Self {
        assert!(
            !frames.is_empty(),
            "a spinner must contain at least one frame"
        );
        assert!(!interval.is_zero(), "a spinner interval must be non-zero");
        let (min_frame_width, max_frame_width) = frame_widths(frames);
        Self {
            frames,
            interval,
            frame_index: 0,
            elapsed_in_frame: Duration::ZERO,
            running: true,
            label: None,
            style: Style::new(),
            indicator_style: Style::new(),
            min_frame_width,
            max_frame_width,
        }
    }

    /// Advances the animation by `elapsed` and reports whether the visible frame changed.
    ///
    /// This method has no effect while the spinner is paused.
    pub fn advance(&mut self, elapsed: Duration) -> bool {
        if !self.running || elapsed.is_zero() {
            return false;
        }
        let previous_index = self.frame_index;
        self.seek_from_current(elapsed);
        self.frame_index != previous_index
    }

    /// Returns the time until the next frame, or `None` while paused.
    #[must_use]
    pub fn next_frame_in(&self) -> Option<Duration> {
        self.running
            .then(|| self.interval.saturating_sub(self.elapsed_in_frame))
    }

    /// Pauses the spinner without changing its phase.
    pub const fn pause(&mut self) {
        self.running = false;
    }

    /// Resumes the spinner without changing its phase.
    pub const fn resume(&mut self) {
        self.running = true;
    }

    /// Toggles between running and paused.
    pub const fn toggle(&mut self) {
        self.running = !self.running;
    }

    /// Returns whether the spinner is running.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.running
    }

    /// Returns to the first frame while preserving the running state.
    pub const fn reset(&mut self) {
        self.frame_index = 0;
        self.elapsed_in_frame = Duration::ZERO;
    }

    /// Returns to the first frame and resumes animation.
    pub const fn restart(&mut self) {
        self.reset();
        self.resume();
    }

    /// Sets the animation phase to the position represented by `elapsed`.
    ///
    /// Seeking works while paused and does not change the running state.
    pub fn seek(&mut self, elapsed: Duration) {
        let interval_nanos = self.interval.as_nanos();
        let elapsed_nanos = elapsed.as_nanos();
        let frame_offset = elapsed_nanos / interval_nanos;
        self.frame_index = modulo_as_usize(frame_offset, self.frames.len());
        self.elapsed_in_frame = duration_from_nanos(elapsed_nanos % interval_nanos);
    }

    /// Moves by a signed number of frames and starts the selected frame from its beginning.
    pub fn step_frames(&mut self, steps: isize) {
        let offset = steps.unsigned_abs() % self.frames.len();
        self.frame_index = if steps.is_negative() {
            (self.frame_index + self.frames.len() - offset) % self.frames.len()
        } else {
            (self.frame_index + offset) % self.frames.len()
        };
        self.elapsed_in_frame = Duration::ZERO;
    }

    /// Changes the frame interval without changing the visible frame or running state.
    ///
    /// Any elapsed time within the current frame is discarded, so the current frame begins a new
    /// interval at the updated cadence.
    ///
    /// # Panics
    ///
    /// Panics when `interval` is zero.
    pub fn set_interval(&mut self, interval: Duration) {
        assert!(!interval.is_zero(), "a spinner interval must be non-zero");
        self.interval = interval;
        self.elapsed_in_frame = Duration::ZERO;
    }

    /// Overrides the frame interval and resets the phase.
    ///
    /// # Panics
    ///
    /// Panics when `interval` is zero.
    #[must_use]
    pub fn interval(mut self, interval: Duration) -> Self {
        assert!(!interval.is_zero(), "a spinner interval must be non-zero");
        self.interval = interval;
        self.reset();
        self
    }

    /// Adds a label after the spinner.
    #[must_use]
    pub fn label(mut self, label: impl Into<Line<'a>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the base style used by the spinner and label.
    #[must_use]
    pub const fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Sets the style patched onto the spinner frame.
    #[must_use]
    pub const fn spinner_style(mut self, style: Style) -> Self {
        self.indicator_style = style;
        self
    }

    /// Returns the currently visible frame.
    #[must_use]
    pub const fn current_frame(&self) -> &'a str {
        self.frames[self.frame_index]
    }

    /// Returns the index of the currently visible frame.
    #[must_use]
    pub const fn frame_index(&self) -> usize {
        self.frame_index
    }

    /// Returns the number of frames.
    #[must_use]
    pub const fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Returns the duration of each frame.
    #[must_use]
    pub const fn frame_interval(&self) -> Duration {
        self.interval
    }

    /// Returns the minimum frame width in terminal cells.
    #[must_use]
    pub const fn min_frame_width(&self) -> usize {
        self.min_frame_width
    }

    /// Returns the maximum frame width in terminal cells.
    #[must_use]
    pub const fn max_frame_width(&self) -> usize {
        self.max_frame_width
    }

    fn seek_from_current(&mut self, elapsed: Duration) {
        let interval_nanos = self.interval.as_nanos();
        let total_nanos = self
            .elapsed_in_frame
            .as_nanos()
            .saturating_add(elapsed.as_nanos());
        let frame_offset = total_nanos / interval_nanos;
        let offset = modulo_as_usize(frame_offset, self.frames.len());
        self.frame_index = (self.frame_index + offset) % self.frames.len();
        self.elapsed_in_frame = duration_from_nanos(total_nanos % interval_nanos);
    }
}

impl Widget for &Spinner<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        let row = Rect::new(area.x, area.y, area.width, 1);
        buf.set_style(row, self.style);

        let frame_width = self.max_frame_width.min(usize::from(area.width));
        for offset in 0..frame_width {
            let offset = u16::try_from(offset).unwrap_or(u16::MAX);
            buf[(area.x.saturating_add(offset), area.y)].set_symbol(" ");
        }
        let frame_style = self.style.patch(self.indicator_style);
        buf.set_stringn(
            area.x,
            area.y,
            self.current_frame(),
            frame_width,
            frame_style,
        );

        let Some(label) = &self.label else {
            return;
        };
        let label_offset = self.max_frame_width.saturating_add(1);
        let Ok(label_offset) = u16::try_from(label_offset) else {
            return;
        };
        if label_offset >= area.width {
            return;
        }
        let label_area = Rect::new(area.x + label_offset, area.y, area.width - label_offset, 1);
        label.render(label_area, buf);
    }
}

fn frame_widths(frames: &[&str]) -> (usize, usize) {
    frames.iter().fold((usize::MAX, 0), |(min, max), frame| {
        let width = Line::from(*frame).width();
        (min.min(width), max.max(width))
    })
}

fn modulo_as_usize(value: u128, modulus: usize) -> usize {
    let modulus = modulus as u128;
    usize::try_from(value % modulus).unwrap_or(0)
}

fn duration_from_nanos(nanos: u128) -> Duration {
    const NANOS_PER_SECOND: u128 = 1_000_000_000;
    let seconds = u64::try_from(nanos / NANOS_PER_SECOND).unwrap_or(u64::MAX);
    let subsec_nanos = u32::try_from(nanos % NANOS_PER_SECOND).unwrap_or(0);
    Duration::new(seconds, subsec_nanos)
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use super::*;
    use ratatui_core::style::{Color, Modifier};

    const FRAMES: &[&str] = &["a", "bb", "c"];

    fn spinner() -> Spinner<'static> {
        Spinner::from_frames(FRAMES, Duration::from_millis(100))
    }

    #[test]
    fn advances_at_frame_boundaries() {
        let mut spinner = spinner();
        assert!(!spinner.advance(Duration::from_millis(99)));
        assert_eq!(spinner.current_frame(), "a");
        assert!(spinner.advance(Duration::from_millis(1)));
        assert_eq!(spinner.current_frame(), "bb");
        assert_eq!(spinner.next_frame_in(), Some(Duration::from_millis(100)));
    }

    #[test]
    fn split_and_combined_advances_have_the_same_phase() {
        let mut split = spinner();
        split.advance(Duration::from_millis(125));
        split.advance(Duration::from_millis(240));

        let mut combined = spinner();
        combined.advance(Duration::from_millis(365));

        assert_eq!(split.current_frame(), combined.current_frame());
        assert_eq!(split.next_frame_in(), combined.next_frame_in());
    }

    #[test]
    fn skips_frames_wraps_full_cycles_and_handles_large_durations() {
        let mut skipped = spinner();
        assert!(skipped.advance(Duration::from_millis(250)));
        assert_eq!(skipped.current_frame(), "c");
        assert_eq!(skipped.next_frame_in(), Some(Duration::from_millis(50)));

        let mut full_cycle = spinner();
        assert!(!full_cycle.advance(Duration::from_millis(300)));
        assert_eq!(full_cycle.current_frame(), "a");
        assert_eq!(full_cycle.next_frame_in(), Some(Duration::from_millis(100)));

        let mut advanced = spinner();
        advanced.advance(Duration::MAX);
        let mut sought = spinner();
        sought.seek(Duration::MAX);
        assert_eq!(advanced.current_frame(), sought.current_frame());
        assert_eq!(advanced.next_frame_in(), sought.next_frame_in());
    }

    #[test]
    fn pause_reset_restart_and_seek_have_explicit_semantics() {
        let mut spinner = spinner();
        spinner.advance(Duration::from_millis(150));
        spinner.toggle();
        assert!(!spinner.advance(Duration::from_secs(1)));
        assert_eq!(spinner.current_frame(), "bb");
        assert_eq!(spinner.next_frame_in(), None);

        spinner.resume();
        assert!(spinner.is_running());
        spinner.pause();

        spinner.seek(Duration::from_millis(250));
        assert_eq!(spinner.current_frame(), "c");
        spinner.reset();
        assert_eq!(spinner.current_frame(), "a");
        assert!(!spinner.is_running());
        spinner.restart();
        assert!(spinner.is_running());
    }

    #[test]
    fn stepping_wraps_in_both_directions_and_resets_frame_progress() {
        let mut spinner = spinner();
        spinner.advance(Duration::from_millis(50));

        spinner.step_frames(4);
        assert_eq!(spinner.frame_index(), 1);
        assert_eq!(spinner.next_frame_in(), Some(Duration::from_millis(100)));

        spinner.step_frames(-2);
        assert_eq!(spinner.frame_index(), 2);
        assert_eq!(spinner.current_frame(), "c");
    }

    #[test]
    fn changing_interval_preserves_the_visible_frame_and_running_state() {
        let mut spinner = spinner();
        spinner.advance(Duration::from_millis(150));
        spinner.pause();

        spinner.set_interval(Duration::from_millis(25));

        assert_eq!(spinner.current_frame(), "bb");
        assert_eq!(spinner.frame_interval(), Duration::from_millis(25));
        assert!(!spinner.is_running());
        assert_eq!(spinner.next_frame_in(), None);
        spinner.resume();
        assert_eq!(spinner.next_frame_in(), Some(Duration::from_millis(25)));
    }

    #[test]
    fn a_builtin_preset_can_borrow_a_local_label() {
        let label = String::from("local label");
        let spinner = Spinner::new(crate::presets::cli_spinners::DOTS).label(label.as_str());

        assert_eq!(
            spinner.frame_count(),
            crate::presets::cli_spinners::DOTS.frames().len()
        );
    }

    #[test]
    fn rendering_is_observational_and_anchors_the_label() {
        let mut spinner = spinner()
            .label(Line::from("label"))
            .style(Style::new().fg(Color::Blue))
            .spinner_style(Style::new().fg(Color::Red).add_modifier(Modifier::BOLD));
        spinner.advance(Duration::from_millis(200));
        let before = (spinner.current_frame(), spinner.next_frame_in());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 2));

        (&spinner).render(buffer.area, &mut buffer);
        (&spinner).render(buffer.area, &mut buffer);

        assert_eq!(before, (spinner.current_frame(), spinner.next_frame_in()));
        assert_eq!(buffer[(3, 0)].symbol(), "l");
        assert_eq!(buffer[(0, 0)].fg, Color::Red);
        assert_eq!(buffer[(3, 0)].fg, Color::Blue);
        assert_eq!(buffer[(0, 1)].fg, Color::Reset);
        assert!(buffer[(0, 0)].modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn rendering_clips_empty_and_small_areas() {
        let spinner = spinner().label("label");
        let mut buffer = Buffer::empty(Rect::new(2, 2, 2, 1));
        (&spinner).render(Rect::new(0, 0, 0, 0), &mut buffer);
        (&spinner).render(Rect::new(1, 2, 2, 1), &mut buffer);
    }

    #[test]
    #[should_panic(expected = "at least one frame")]
    fn rejects_empty_frames() {
        let _ = Spinner::from_frames(&[], Duration::from_millis(1));
    }

    #[test]
    #[should_panic(expected = "non-zero")]
    fn rejects_zero_interval() {
        let _ = Spinner::from_frames(&["x"], Duration::ZERO);
    }
}
