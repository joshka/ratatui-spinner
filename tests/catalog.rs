use core::time::Duration;
use std::collections::HashSet;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::widgets::Widget;
use ratatui_spinner::{Preset, Spinner, presets};

#[test]
fn source_catalogs_keep_the_expected_entries() {
    assert_eq!(presets::cli_spinners::ALL.len(), 82);
    assert_eq!(presets::throbber_widgets::ALL.len(), 23);
    assert_unique_names(presets::cli_spinners::ALL);
    assert_unique_names(presets::throbber_widgets::ALL);
    assert_eq!(
        presets::cli_spinners::find("Dots"),
        Some(presets::cli_spinners::DOTS)
    );
    assert_eq!(
        presets::throbber_widgets::find("ASCII"),
        Some(presets::throbber_widgets::ASCII)
    );
    assert_eq!(presets::cli_spinners::find("missing"), None);
}

#[test]
fn every_catalog_frame_renders() {
    let catalogs = [presets::cli_spinners::ALL, presets::throbber_widgets::ALL];
    for preset in catalogs.into_iter().flatten().copied() {
        assert!(
            !preset.frames().is_empty(),
            "{} has no frames",
            preset.name()
        );
        assert_ne!(
            preset.interval(),
            Duration::ZERO,
            "{} is static",
            preset.name()
        );

        let mut spinner = Spinner::new(preset).label(" review");
        let width = spinner.max_frame_width().saturating_add(16);
        let width = u16::try_from(width).unwrap_or(u16::MAX);
        let area = Rect::new(0, 0, width, 1);
        for frame_index in 0..spinner.frame_count() {
            let elapsed = preset
                .interval()
                .saturating_mul(u32::try_from(frame_index).unwrap_or(u32::MAX));
            spinner.seek(elapsed);
            let mut buffer = Buffer::empty(area);
            (&spinner).render(area, &mut buffer);
        }
    }
}

fn assert_unique_names(presets: &[Preset]) {
    let mut names = HashSet::new();
    for preset in presets {
        assert!(
            names.insert(preset.name()),
            "duplicate name: {}",
            preset.name()
        );
    }
}
