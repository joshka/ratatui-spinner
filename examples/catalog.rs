use std::io;
use std::time::Instant;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, ValueEnum};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use ratatui_spinner::{Preset, Spinner, presets};

fn main() -> io::Result<()> {
    let selection = Selection::parse();
    let app = App::new(&selection);
    ratatui::run(|terminal| app.run(terminal))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum Source {
    #[value(name = "cli-spinners", alias = "cli")]
    CliSpinners,
    #[value(
        name = "throbber-widgets-tui",
        alias = "throbber",
        alias = "throbber-widgets"
    )]
    ThrobberWidgets,
}

impl Source {
    const fn name(self) -> &'static str {
        match self {
            Self::CliSpinners => "cli-spinners",
            Self::ThrobberWidgets => "throbber-widgets-tui",
        }
    }

    const fn presets(self) -> &'static [Preset] {
        match self {
            Self::CliSpinners => presets::cli_spinners::ALL,
            Self::ThrobberWidgets => presets::throbber_widgets::ALL,
        }
    }

    const fn next(self) -> Self {
        match self {
            Self::CliSpinners => Self::ThrobberWidgets,
            Self::ThrobberWidgets => Self::CliSpinners,
        }
    }
}

/// Browse and exercise every built-in spinner preset.
#[derive(Debug, Parser)]
struct Selection {
    /// Source catalog to open.
    #[arg(long, value_enum, default_value = "cli-spinners")]
    source: Source,

    /// Original preset name to select (case-insensitive).
    #[arg(long = "preset")]
    preset_name: Option<String>,
}

struct App {
    source: Source,
    preset_index: usize,
    speed_index: usize,
    spinner: Spinner<'static>,
}

impl App {
    fn new(selection: &Selection) -> Self {
        let preset_index = selection.preset_name.as_deref().map_or(0, |name| {
            selection
                .source
                .presets()
                .iter()
                .position(|preset| preset.name().eq_ignore_ascii_case(name))
                .unwrap_or_else(|| {
                    Selection::command()
                        .error(
                            ErrorKind::InvalidValue,
                            format!(
                                "unknown preset {name:?} in the {} catalog",
                                selection.source.name()
                            ),
                        )
                        .exit()
                })
        });
        let mut app = Self {
            source: selection.source,
            preset_index,
            speed_index: 1,
            spinner: Spinner::new(selection.source.presets()[preset_index]),
        };
        app.rebuild_spinner();
        app
    }

    fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut last_advance = Instant::now();
        loop {
            terminal.draw(|frame| self.render(frame))?;

            let event = match self.spinner.next_frame_in() {
                Some(timeout) if event::poll(timeout)? => Some(event::read()?),
                Some(_) => None,
                None => Some(event::read()?),
            };
            let now = Instant::now();
            self.spinner.advance(now.duration_since(last_advance));
            last_advance = now;

            if event.is_some_and(|event| self.handle_event(&event)) {
                return Ok(());
            }
        }
    }

    fn handle_event(&mut self, event: &Event) -> bool {
        let Event::Key(key) = event else {
            return false;
        };
        if key.kind != KeyEventKind::Press {
            return false;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return true,
            KeyCode::Tab => {
                self.source = self.source.next();
                self.preset_index = 0;
                self.rebuild_spinner();
            }
            KeyCode::Left => self.select_previous(),
            KeyCode::Right => self.select_next(),
            KeyCode::Char(' ') => self.spinner.toggle(),
            KeyCode::Char('r') => self.spinner.reset(),
            KeyCode::Char('R') => self.spinner.restart(),
            KeyCode::Char('.') => self.spinner.step_frames(1),
            KeyCode::Char('+' | '=') => self.speed_up(),
            KeyCode::Char('-') => self.slow_down(),
            _ => {}
        }
        false
    }

    fn select_previous(&mut self) {
        self.preset_index = self
            .preset_index
            .checked_sub(1)
            .unwrap_or_else(|| self.source.presets().len() - 1);
        self.rebuild_spinner();
    }

    fn select_next(&mut self) {
        self.preset_index = (self.preset_index + 1) % self.source.presets().len();
        self.rebuild_spinner();
    }

    fn speed_up(&mut self) {
        self.speed_index = self.speed_index.saturating_sub(1);
        self.update_interval();
    }

    fn slow_down(&mut self) {
        self.speed_index = (self.speed_index + 1).min(2);
        self.update_interval();
    }

    fn update_interval(&mut self) {
        let preset = self.source.presets()[self.preset_index];
        self.spinner
            .set_interval(Self::scaled_interval(preset, self.speed_index));
    }

    fn rebuild_spinner(&mut self) {
        let preset = self.source.presets()[self.preset_index];
        self.spinner = Spinner::new(preset)
            .with_interval(Self::scaled_interval(preset, self.speed_index))
            .label("Loading spinner catalog")
            .style(Style::new().fg(Color::Gray))
            .spinner_style(Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD));
    }

    fn scaled_interval(preset: Preset, speed_index: usize) -> std::time::Duration {
        match speed_index {
            0 => preset.interval() / 2,
            1 => preset.interval(),
            _ => preset.interval().saturating_mul(2),
        }
    }

    fn render(&self, frame: &mut Frame) {
        let [heading, details_area, preview, help] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(6),
            Constraint::Length(3),
            Constraint::Min(2),
        ])
        .areas(frame.area());
        let preset = self.source.presets()[self.preset_index];

        frame.render_widget(
            Paragraph::new(Line::styled(
                "ratatui-spinner catalog",
                Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ))
            .block(Block::new().borders(Borders::ALL)),
            heading,
        );
        let details = format!(
            "source: {}\nname: {} ({}/{})\nframes: {}  interval: {} ms\nwidth: {}..{} cells  speed: {}  state: {}",
            self.source.name(),
            preset.name(),
            self.preset_index + 1,
            self.source.presets().len(),
            self.spinner.frame_count(),
            self.spinner.interval().as_millis(),
            self.spinner.min_frame_width(),
            self.spinner.max_frame_width(),
            ["2×", "1×", "½×"][self.speed_index],
            if self.spinner.is_running() {
                "running"
            } else {
                "paused"
            },
        );
        frame.render_widget(Paragraph::new(details), details_area);
        frame.render_widget(
            Block::new().borders(Borders::ALL).title(" Preview "),
            preview,
        );
        frame.render_widget(
            &self.spinner,
            preview.inner(ratatui::layout::Margin::new(1, 1)),
        );
        frame.render_widget(
            Paragraph::new(vec![
                Line::from("←/→ preset  Tab source  Space pause  q quit"),
                Line::from("r reset  R restart  . step  +/- speed"),
            ]),
            help,
        );
    }
}
