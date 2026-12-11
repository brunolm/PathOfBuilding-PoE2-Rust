//! Loupe: press a hotkey over an item in Path of Exile 2 and an overlay shows what the item
//! would change on the open build. `pob_loupe` takes the hotkey and copies the item; this
//! evaluates it and draws the overlay.

mod overlay;
mod report;
mod verdict;

use std::time::{Duration, Instant};

use eframe::egui::{self, Context};

use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::tabs::items::tooltip::Tooltip;
use overlay::Layout;
use report::Report;

/// The overlay closes on its own after this long.
const TIMEOUT: Duration = Duration::from_secs(30);
/// Moving the mouse further than this (in points of the overlay's monitor) closes it.
const MOVE_DISMISS: f32 = 48.0;
const POLL: Duration = Duration::from_millis(50);

pub struct Loupe {
    /// Whether the hotkey may be installed; not in smoke tests.
    hook_allowed: bool,
    running: Option<(pob_loupe::Options, pob_loupe::Loupe)>,
    /// The options the hotkey last failed to install with; tried again once they change.
    failed: Option<pob_loupe::Options>,
    pending: Option<Capture>,
    shown: Option<Shown>,
}

struct Capture {
    text: String,
    cursor: Option<[i32; 2]>,
    /// Copied in the game, rather than passed on the command line.
    from_game: bool,
}

struct Shown {
    report: Report,
    layout: Layout,
    cursor: Option<[i32; 2]>,
    from_game: bool,
    since: Instant,
}

impl Loupe {
    /// `test_item`: item text to show at start, as if copied in the game.
    pub fn new(hook_allowed: bool, test_item: Option<String>) -> Self {
        let pending = test_item.map(|text| Capture { text, cursor: pob_loupe::cursor_position(), from_game: false });
        Self { hook_allowed, running: None, failed: None, pending, shown: None }
    }

    /// Takes the hotkey's events. Runs while the window is minimised too, and then asks for a
    /// paint so the overlay still shows.
    pub fn logic(&mut self, ctx: &Context) {
        while let Some(event) = self.running.as_ref().and_then(|(_, loupe)| loupe.poll()) {
            match event {
                pob_loupe::Event::Item(text) => self.pending = Some(Capture { text, cursor: pob_loupe::cursor_position(), from_game: true }),
                pob_loupe::Event::NoItem | pob_loupe::Event::Dismiss => {
                    self.pending = None;
                    self.shown = None;
                }
            }
        }
        if self.pending.is_some() || self.shown.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
    }

    pub fn ui(&mut self, ctx: &Context, settings: &Settings, build: Option<&BuildState>) {
        self.sync(ctx, settings);
        if let Some(capture) = self.pending.take() {
            let report = match build {
                Some(build) => report::evaluate(build, settings, &capture.text),
                None => no_build_report(),
            };
            let layout = Layout::new(ctx, &report, capture.cursor);
            self.shown = Some(Shown { report, layout, cursor: capture.cursor, from_game: capture.from_game, since: Instant::now() });
        }
        let Some(shown) = &self.shown else { return };
        if shown.dismissed() {
            self.shown = None;
            return;
        }
        overlay::show(ctx, &shown.report, &shown.layout);
        ctx.request_repaint_after(POLL);
    }

    /// Installs, replaces or removes the hotkey to match the settings.
    fn sync(&mut self, ctx: &Context, settings: &Settings) {
        let wanted = (self.hook_allowed && settings.loupe_enabled).then(|| pob_loupe::Options {
            hotkey: settings.loupe_hotkey.parse().unwrap_or_default(),
            advanced_copy: settings.loupe_advanced_copy,
            restore_clipboard: true,
        });
        if self.running.as_ref().map(|(options, _)| *options) == wanted {
            return;
        }
        self.running = None;
        let Some(options) = wanted.filter(|o| self.failed != Some(*o)) else { return };
        let repaint = ctx.clone();
        match pob_loupe::Loupe::start(options, move || repaint.request_repaint()) {
            Ok(loupe) => self.running = Some((options, loupe)),
            Err(err) => {
                eprintln!("Loupe: couldn't install the {} hotkey: {err}", options.hotkey);
                self.failed = Some(options);
            }
        }
    }
}

impl Shown {
    fn dismissed(&self) -> bool {
        if self.since.elapsed() > TIMEOUT {
            return true;
        }
        if !self.from_game {
            return false;
        }
        let moved = match (self.cursor, pob_loupe::cursor_position()) {
            (Some([x0, y0]), Some([x, y])) => (((x - x0).pow(2) + (y - y0).pow(2)) as f32).sqrt(),
            _ => 0.0,
        };
        moved > MOVE_DISMISS * self.layout.scale() || !pob_loupe::game_in_front()
    }
}

fn no_build_report() -> Report {
    let mut tt = Tooltip::new();
    tt.add_line(16.0, "^7Open a build in Path of Building to compare items with it.");
    Report { verdict: tt.doc(600.0), item: Tooltip::new().doc(600.0) }
}
