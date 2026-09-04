# ratatui-spinner

`ratatui-spinner` provides time-aware spinner widgets for
[Ratatui](https://ratatui.rs). It includes the complete spinner catalogs currently used by
`spinners` and `throbber-widgets-tui`, kept in separate namespaces while their Unicode and timing
behavior is reviewed.

## Why the application advances time

A `Spinner` owns its animation phase but deliberately does not own a clock. The application passes
elapsed time to `Spinner::advance` and renders it through `Widget for &Spinner`.

This keeps rendering deterministic and independent of redraw frequency. Advancing inside `render`
would make unrelated input and resize events alter animation speed. Reading `Instant::now()` inside
the widget would hide a host dependency, prevent `no_std` use, and still would not make Ratatui draw
a new frame. `next_frame_in` instead tells the application when another draw will become useful.

The state remains inside `Spinner`; a separate `StatefulWidget` state object would require callers
to keep two values synchronized without improving the normal use case. The approach follows
Ratatui's [immutable shared-reference widget pattern][state-patterns]. It deliberately avoids the
worker-thread, stream, and lock approach explored in the
[`spinners` Ratatui PR](https://github.com/FGRibreau/spinners/pull/38).

## Basic usage

```rust
use std::time::{Duration, Instant};

use crossterm::event;
use ratatui_spinner::{Spinner, presets};

let mut spinner = Spinner::new(presets::cli_spinners::DOTS).label("Loading");
let mut last_advance = Instant::now();

loop {
    let has_event = event::poll(spinner.next_frame_in().unwrap_or(Duration::MAX))?;
    let now = Instant::now();
    spinner.advance(now.duration_since(last_advance));
    last_advance = now;

    if has_event {
        // Advance before handling a pause event so the phase includes all preceding work.
        let event = event::read()?;
        // handle_event(event, &mut spinner);
    }

    terminal.draw(|frame| frame.render_widget(&spinner, frame.area()))?;
}
# Ok::<(), std::io::Error>(())
```

For several spinners, advance each with the same measured duration and wait for the earliest active
deadline:

```rust
let timeout = spinners
    .iter()
    .filter_map(Spinner::next_frame_in)
    .min();
```

An async application uses the same boundary: race its input receive operation against a runtime
timer for the minimum deadline, measure the actual duration when either completes, call `advance`,
then update application state and draw. The crate does not depend on or select an async runtime.

## Presets and catalog review

The initial review keeps source catalogs separate:

- `presets::cli_spinners` contains 82 presets with their original intervals.
- `presets::throbber_widgets` contains 23 symbol sets using the source demo's 250 ms cadence.

Run the interactive catalog with:

```sh
cargo run --example catalog
```

Select a deterministic starting point with `--source` and `--preset`:

```sh
cargo run --example catalog -- --source throbber --preset ASCII
```

The generated [preset audit](docs/PRESET_AUDIT.md) records width, whitespace, Unicode, cadence,
size, and duplicate-sequence concerns without excluding entries before review. Regenerate it with:

```sh
cargo run --quiet --example audit > docs/PRESET_AUDIT.md
```

## Terminal tapes

The repository tracks VHS-compatible tape sources but no rendered media. Always send output to an
external temporary directory:

```sh
recording_dir="$(mktemp -d)"
cargo build --quiet --example catalog
example_path="$PWD/target/debug/examples:$PATH"
PATH="$example_path" vhs tapes/basic.tape -o "$recording_dir/basic.gif"
PATH="$example_path" vhs tapes/catalog.tape -o "$recording_dir/catalog.gif"
PATH="$example_path" betamax run tapes/basic.tape \
    -o "$recording_dir/basic-betamax.gif"
```

VHS is the authoritative visual check for the Unicode catalog. Betamax validates both scripts and
runs the ASCII-focused tape; complex Unicode rendering remains a best-effort check.

```sh
vhs validate 'tapes/*.tape'
betamax validate 'tapes/*.tape'
```

## License

Licensed under either the Apache License, Version 2.0 or the MIT license at your option. See
[THIRD_PARTY.md](THIRD_PARTY.md) for the catalog sources and their notices.

[state-patterns]: https://github.com/ratatui/ratatui/tree/main/examples/concepts/state
