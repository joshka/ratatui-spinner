//! Time-aware spinner widgets for [Ratatui].
//!
//! `Spinner` keeps its animation phase, but it does not own a clock. Applications explicitly pass
//! elapsed time to [`Spinner::advance`] and render the spinner by shared reference:
//!
//! ```
//! use core::time::Duration;
//!
//! use ratatui_core::buffer::Buffer;
//! use ratatui_core::layout::Rect;
//! use ratatui_core::widgets::Widget;
//! use ratatui_spinner::{Spinner, presets};
//!
//! let mut spinner = Spinner::new(presets::cli_spinners::DOTS);
//! spinner.advance(Duration::from_millis(80));
//!
//! let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 1));
//! (&spinner).render(buffer.area, &mut buffer);
//! ```
//!
//! Playback is controlled separately from rendering. [`Spinner::phase`] and [`Spinner::seek`]
//! expose a bounded time position, while [`Spinner::step_frames`] and
//! [`Spinner::set_direction`] provide direct controls. [`Spinner::to_line`] and
//! [`Spinner::to_text`] produce styled snapshots for composition inside other widgets.
//!
//! This implements `Widget for &Spinner`, following Ratatui's [immutable shared-reference
//! pattern]. Rendering only observes the current phase; [`Spinner::advance`],
//! [`Spinner::pause`], and [`Spinner::reset`] make mutations explicit. A separate
//! `StatefulWidget` state value would split one coherent spinner across two values without a
//! demonstrated sharing or reuse benefit.
//!
//! Advancing during rendering would couple animation speed to redraw frequency. Reading
//! `Instant::now()` internally would hide a host dependency and prevent `no_std` use, so the
//! application supplies a `Duration` from its chosen clock. [`Spinner::next_frame_in`] remains
//! necessary because a widget cannot schedule Ratatui's next draw. This crate deliberately avoids
//! the worker-thread, stream, and lock design explored in the [`spinners` Ratatui PR].
//!
//! [Ratatui]: https://ratatui.rs
//! [immutable shared-reference pattern]: https://github.com/ratatui/ratatui/tree/main/examples/concepts/state
//! [`spinners` Ratatui PR]: https://github.com/FGRibreau/spinners/pull/38

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod preset;
pub mod presets;
mod spinner;

pub use preset::Preset;
pub use spinner::{PlaybackDirection, Spinner};
