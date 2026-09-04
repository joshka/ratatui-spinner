use alloc::vec::Vec;
use core::time::Duration;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Rect};
use ratatui_core::style::{Style, Styled};
use ratatui_core::text::{Line, Span, Text};
use ratatui_core::widgets::Widget;

use crate::Preset;

/// The direction in which elapsed time and positive frame steps move through an animation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PlaybackDirection {
    /// Moves from the first frame toward the last frame.
    #[default]
    Forward,
    /// Moves from the first frame to the final frame, then continues backward.
    Reverse,
}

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
    direction: PlaybackDirection,
    label: Option<Line<'a>>,
    style: Style,
    indicator_style: Style,
    alignment: Alignment,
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
            direction: PlaybackDirection::Forward,
            label: None,
            style: Style::new(),
            indicator_style: Style::new(),
            alignment: Alignment::Left,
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
    ///
    /// Ratatui's [`ratatui_core::style::Stylize`] trait also defines a consuming `reset` method for
    /// clearing styles. If that trait is in scope, call this playback control as
    /// [`reset_phase`](Self::reset_phase) or as `Spinner::reset(&mut spinner)` to disambiguate it.
    pub const fn reset(&mut self) {
        self.reset_phase();
    }

    /// Returns to the first frame while preserving the running state.
    ///
    /// This is the unambiguous form of [`reset`](Self::reset) for code that imports Ratatui's
    /// [`ratatui_core::style::Stylize`] trait.
    pub const fn reset_phase(&mut self) {
        self.frame_index = 0;
        self.elapsed_in_frame = Duration::ZERO;
    }

    /// Returns to the first frame and resumes animation.
    pub const fn restart(&mut self) {
        self.reset_phase();
        self.resume();
    }

    /// Sets the animation phase to the position represented by `elapsed`.
    ///
    /// Seeking works while paused and does not change the running state. The phase follows the
    /// frame slice's ordering, regardless of the configured [`PlaybackDirection`].
    pub fn seek(&mut self, elapsed: Duration) {
        let interval_nanos = self.interval.as_nanos();
        let elapsed_nanos = elapsed.as_nanos();
        let frame_offset = elapsed_nanos / interval_nanos;
        self.frame_index = modulo_as_usize(frame_offset, self.frames.len());
        self.elapsed_in_frame = duration_from_nanos(elapsed_nanos % interval_nanos);
    }

    /// Moves by a signed number of frames and starts the selected frame from its beginning.
    ///
    /// Positive values move in the configured [`PlaybackDirection`]; negative values move in the
    /// opposite direction. A zero step has no effect.
    pub fn step_frames(&mut self, steps: isize) {
        if steps == 0 {
            return;
        }
        let offset = steps.unsigned_abs() % self.frames.len();
        let moves_forward =
            steps.is_negative() == matches!(self.direction, PlaybackDirection::Reverse);
        if moves_forward {
            self.frame_index = (self.frame_index + offset) % self.frames.len();
        } else {
            self.frame_index = (self.frame_index + self.frames.len() - offset) % self.frames.len();
        }
        self.elapsed_in_frame = Duration::ZERO;
    }

    /// Sets the direction used by future advancement and frame steps.
    ///
    /// Changing direction preserves the visible frame, elapsed frame time, and running state.
    pub const fn set_direction(&mut self, direction: PlaybackDirection) {
        self.direction = direction;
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
    pub fn with_interval(mut self, interval: Duration) -> Self {
        assert!(!interval.is_zero(), "a spinner interval must be non-zero");
        self.interval = interval;
        self.reset();
        self
    }

    /// Sets the initial animation phase.
    #[must_use]
    pub fn with_phase(mut self, phase: Duration) -> Self {
        self.seek(phase);
        self
    }

    /// Sets the playback direction.
    #[must_use]
    pub const fn direction(mut self, direction: PlaybackDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Adds a label after the spinner.
    #[must_use]
    pub fn label(mut self, label: impl Into<Line<'a>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces the label displayed after the spinner.
    pub fn set_label(&mut self, label: impl Into<Line<'a>>) {
        self.label = Some(label.into());
    }

    /// Removes the label displayed after the spinner.
    pub fn clear_label(&mut self) {
        self.label = None;
    }

    /// Returns the optional label displayed after the spinner.
    #[must_use]
    pub const fn label_ref(&self) -> Option<&Line<'a>> {
        self.label.as_ref()
    }

    /// Sets the base style used by the spinner and label.
    #[must_use]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Sets the style patched onto the spinner frame.
    #[must_use]
    pub const fn spinner_style(mut self, style: Style) -> Self {
        self.indicator_style = style;
        self
    }

    /// Sets the horizontal alignment within the rendered area.
    #[must_use]
    pub const fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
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

    /// Returns the elapsed time within the currently visible frame.
    #[must_use]
    pub const fn frame_elapsed(&self) -> Duration {
        self.elapsed_in_frame
    }

    /// Returns the current elapsed-time position within one animation cycle.
    ///
    /// Passing the returned value to [`seek`](Self::seek) restores the same frame and remainder.
    /// Phase follows the frame slice's ordering and is independent of [`PlaybackDirection`].
    #[must_use]
    pub fn phase(&self) -> Duration {
        let frame_nanos = self
            .interval
            .as_nanos()
            .saturating_mul(self.frame_index as u128);
        duration_from_nanos(frame_nanos.saturating_add(self.elapsed_in_frame.as_nanos()))
    }

    /// Returns the number of frames.
    #[must_use]
    pub const fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Returns the duration of each frame.
    #[must_use]
    pub const fn interval(&self) -> Duration {
        self.interval
    }

    /// Returns the duration of one complete animation cycle.
    #[must_use]
    pub fn cycle_duration(&self) -> Duration {
        let cycle_nanos = self
            .interval
            .as_nanos()
            .saturating_mul(self.frames.len() as u128);
        duration_from_nanos(cycle_nanos)
    }

    /// Returns the configured playback direction.
    #[must_use]
    pub const fn playback_direction(&self) -> PlaybackDirection {
        self.direction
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

    /// Returns a styled, aligned snapshot of the spinner and its optional label.
    #[must_use]
    pub fn to_line(&self) -> Line<'a> {
        let current_width = Line::from(self.current_frame()).width();
        let mut spans = Vec::new();
        spans.push(Span::styled(self.current_frame(), self.indicator_style));

        let frame_padding = self.max_frame_width.saturating_sub(current_width);
        let label_gap = usize::from(self.label.is_some());
        let padding = frame_padding.saturating_add(label_gap);
        if padding > 0 {
            spans.push(Span::raw(" ".repeat(padding)));
        }

        if let Some(label) = &self.label {
            spans.extend(label.spans.iter().cloned().map(|mut span| {
                span.style = label.style.patch(span.style);
                span
            }));
        }

        Line::from(spans)
            .style(self.style)
            .alignment(self.alignment)
    }

    /// Returns a one-line [`Text`] snapshot of the spinner and its optional label.
    #[must_use]
    pub fn to_text(&self) -> Text<'a> {
        Text::from(self.to_line())
    }

    fn seek_from_current(&mut self, elapsed: Duration) {
        let interval_nanos = self.interval.as_nanos();
        let total_nanos = self
            .elapsed_in_frame
            .as_nanos()
            .saturating_add(elapsed.as_nanos());
        let frame_offset = total_nanos / interval_nanos;
        let offset = modulo_as_usize(frame_offset, self.frames.len());
        match self.direction {
            PlaybackDirection::Forward => self.move_forward_frames(offset),
            PlaybackDirection::Reverse => self.move_reverse_frames(offset),
        }
        self.elapsed_in_frame = duration_from_nanos(total_nanos % interval_nanos);
    }

    fn move_forward_frames(&mut self, offset: usize) {
        self.frame_index = (self.frame_index + offset) % self.frames.len();
    }

    fn move_reverse_frames(&mut self, offset: usize) {
        self.frame_index = (self.frame_index + self.frames.len() - offset) % self.frames.len();
    }

    fn rendered_width(&self) -> usize {
        self.max_frame_width
            .saturating_add(self.label.as_ref().map_or(0, |label| 1 + label.width()))
    }
}

impl Styled for Spinner<'_> {
    type Item = Self;

    fn style(&self) -> Style {
        self.style
    }

    fn set_style<S: Into<Style>>(mut self, style: S) -> Self::Item {
        self.style = style.into();
        self
    }
}

impl<'a> From<&Spinner<'a>> for Line<'a> {
    fn from(spinner: &Spinner<'a>) -> Self {
        spinner.to_line()
    }
}

impl<'a> From<&Spinner<'a>> for Text<'a> {
    fn from(spinner: &Spinner<'a>) -> Self {
        spinner.to_text()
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

        let free_width = usize::from(area.width).saturating_sub(self.rendered_width());
        let alignment_offset = match self.alignment {
            Alignment::Left => 0,
            Alignment::Center => free_width / 2,
            Alignment::Right => free_width,
        };
        let alignment_offset = u16::try_from(alignment_offset).unwrap_or(u16::MAX);
        let content_x = area.x.saturating_add(alignment_offset);
        let content_width = area.width.saturating_sub(alignment_offset);

        let frame_width = self.max_frame_width.min(usize::from(content_width));
        for offset in 0..frame_width {
            let offset = u16::try_from(offset).unwrap_or(u16::MAX);
            buf[(content_x.saturating_add(offset), area.y)].set_symbol(" ");
        }
        let frame_style = self.style.patch(self.indicator_style);
        buf.set_stringn(
            content_x,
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
        if label_offset >= content_width {
            return;
        }
        let label_area = Rect::new(
            content_x + label_offset,
            area.y,
            content_width - label_offset,
            1,
        );
        buf.set_line(label_area.x, label_area.y, label, label_area.width);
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

    use ratatui_core::style::{Color, Modifier};

    use super::*;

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
    fn reverse_playback_and_signed_steps_follow_the_configured_direction() {
        let mut spinner = spinner().direction(PlaybackDirection::Reverse);

        spinner.advance(Duration::from_millis(100));
        assert_eq!(spinner.frame_index(), 2);

        spinner.step_frames(1);
        assert_eq!(spinner.frame_index(), 1);
        spinner.step_frames(-1);
        assert_eq!(spinner.frame_index(), 2);

        spinner.advance(Duration::from_millis(40));
        spinner.set_direction(PlaybackDirection::Forward);
        assert_eq!(spinner.frame_index(), 2);
        assert_eq!(spinner.frame_elapsed(), Duration::from_millis(40));
        assert_eq!(spinner.next_frame_in(), Some(Duration::from_millis(60)));
    }

    #[test]
    fn zero_step_preserves_frame_progress() {
        let mut spinner = spinner();
        spinner.advance(Duration::from_millis(40));

        spinner.step_frames(0);

        assert_eq!(spinner.frame_index(), 0);
        assert_eq!(spinner.frame_elapsed(), Duration::from_millis(40));
    }

    #[test]
    fn reset_phase_avoids_the_stylize_reset_name_collision() {
        use ratatui_core::style::Stylize as _;

        let mut spinner = spinner().red();
        spinner.advance(Duration::from_millis(150));
        spinner.reset_phase();

        assert_eq!(spinner.frame_index(), 0);
        assert_eq!(spinner.frame_elapsed(), Duration::ZERO);
    }

    #[test]
    fn phase_round_trips_independently_of_playback_direction() {
        let mut reversed = spinner().direction(PlaybackDirection::Reverse);
        reversed.advance(Duration::from_millis(150));
        assert_eq!(reversed.frame_index(), 2);
        assert_eq!(reversed.phase(), Duration::from_millis(250));
        assert_eq!(reversed.cycle_duration(), Duration::from_millis(300));

        let restored = spinner()
            .with_phase(reversed.phase())
            .direction(PlaybackDirection::Reverse);
        assert_eq!(restored.frame_index(), reversed.frame_index());
        assert_eq!(restored.frame_elapsed(), reversed.frame_elapsed());
    }

    #[test]
    fn changing_interval_preserves_the_visible_frame_and_running_state() {
        let mut spinner = spinner();
        spinner.advance(Duration::from_millis(150));
        spinner.pause();

        spinner.set_interval(Duration::from_millis(25));

        assert_eq!(spinner.current_frame(), "bb");
        assert_eq!(spinner.interval(), Duration::from_millis(25));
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
    fn labels_can_be_replaced_and_removed() {
        let mut spinner = spinner();
        assert!(spinner.label_ref().is_none());

        spinner.set_label("first");
        assert_eq!(spinner.label_ref().map(Line::width), Some(5));
        spinner.set_label("second");
        assert_eq!(spinner.label_ref().map(Line::width), Some(6));
        spinner.clear_label();
        assert!(spinner.label_ref().is_none());
    }

    #[test]
    fn line_and_text_snapshots_preserve_layout_and_style() {
        let label = Line::from(Span::styled("label", Style::new().fg(Color::Green)))
            .style(Style::new().bg(Color::Blue));
        let spinner = spinner()
            .label(label)
            .style(Style::new().fg(Color::Yellow))
            .spinner_style(Style::new().fg(Color::Red).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Right);

        let line = spinner.to_line();
        assert_eq!(line.width(), 8);
        assert_eq!(line.alignment, Some(Alignment::Right));
        assert_eq!(line.style.fg, Some(Color::Yellow));
        assert_eq!(line.spans[0].style.fg, Some(Color::Red));
        assert!(line.spans[0].style.add_modifier.contains(Modifier::BOLD));
        assert_eq!(line.spans[2].style.fg, Some(Color::Green));
        assert_eq!(line.spans[2].style.bg, Some(Color::Blue));

        let converted_line = Line::from(&spinner);
        let text = Text::from(&spinner);
        assert_eq!(converted_line, line);
        assert_eq!(text.lines, alloc::vec![line]);
    }

    #[test]
    fn spinner_implements_styled() {
        let spinner = Styled::set_style(spinner(), Style::new().fg(Color::Cyan));
        assert_eq!(Styled::style(&spinner).fg, Some(Color::Cyan));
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
    fn rendering_honors_center_and_right_alignment() {
        let mut centered_buffer = Buffer::empty(Rect::new(0, 0, 10, 1));
        let centered = spinner().alignment(Alignment::Center);
        (&centered).render(centered_buffer.area, &mut centered_buffer);
        assert_eq!(centered_buffer[(4, 0)].symbol(), "a");

        let mut right_buffer = Buffer::empty(Rect::new(0, 0, 10, 1));
        let right = spinner().alignment(Alignment::Right);
        (&right).render(right_buffer.area, &mut right_buffer);
        assert_eq!(right_buffer[(8, 0)].symbol(), "a");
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
