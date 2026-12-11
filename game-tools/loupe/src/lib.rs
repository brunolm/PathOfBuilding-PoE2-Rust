//! Loupe: press a hotkey over an item in Path of Exile 2 and Path of Building shows what the
//! item would change on the open build.
//!
//! This crate is the game side only: a low-level keyboard hook that takes the hotkey while the
//! game is in front, makes the game copy the hovered item (Ctrl+C), reads the item text from the
//! clipboard and puts the previous clipboard text back. The app evaluates the text and draws the
//! overlay. Other platforms get a listener that never reports anything.

mod hotkey;
#[cfg(windows)]
mod win;

use std::sync::mpsc::{self, Receiver};

pub use hotkey::{Hotkey, ParseHotkeyError};

/// What the listener reports to the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The item text the game copied.
    Item(String),
    /// The hotkey was pressed in the game but no item text arrived (nothing under the cursor).
    NoItem,
    /// Escape was pressed in the game.
    Dismiss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub hotkey: Hotkey,
    /// Ctrl+Alt+C, the game's advanced copy with modifier tiers, instead of Ctrl+C.
    pub advanced_copy: bool,
    /// Puts back the clipboard text from before the copy.
    pub restore_clipboard: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { hotkey: Hotkey::default(), advanced_copy: false, restore_clipboard: true }
    }
}

/// The running hotkey listener; dropping it removes the hook.
pub struct Loupe {
    events: Receiver<Event>,
    #[cfg(windows)]
    _listener: win::Listener,
}

impl Loupe {
    /// Installs the hook. `wake` runs after each event is queued, so the app can repaint.
    pub fn start(options: Options, wake: impl Fn() + Send + Sync + 'static) -> std::io::Result<Self> {
        let (sender, events) = mpsc::channel();
        #[cfg(windows)]
        let listener = win::Listener::start(options, sender, Box::new(wake))?;
        #[cfg(not(windows))]
        let _ = (options, sender, wake);
        Ok(Self {
            events,
            #[cfg(windows)]
            _listener: listener,
        })
    }

    /// The next queued event, without waiting.
    pub fn poll(&self) -> Option<Event> {
        self.events.try_recv().ok()
    }
}

/// The mouse position in physical screen pixels.
pub fn cursor_position() -> Option<[i32; 2]> {
    #[cfg(windows)]
    return win::cursor_position();
    #[cfg(not(windows))]
    None
}

/// A monitor's work area (the screen without the taskbar) in physical pixels, and its scale
/// (1.0 at 96 DPI).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub scale: f32,
}

/// The monitor showing `point` (physical pixels), or the nearest one.
pub fn monitor_at(point: [i32; 2]) -> Option<Monitor> {
    #[cfg(windows)]
    return win::monitor_at(point);
    #[cfg(not(windows))]
    {
        let _ = point;
        None
    }
}

/// Where the overlay's top left corner goes, in physical pixels: beside the cursor, right of
/// it when it fits and left otherwise, so it doesn't cover the item; vertically centred on the
/// cursor; kept inside the work area.
pub fn place_overlay(cursor: [i32; 2], size: [i32; 2], area: &Monitor) -> [i32; 2] {
    let gap = (32.0 * area.scale) as i32;
    let right = cursor[0] + gap;
    let x = if right + size[0] <= area.right { right } else { cursor[0] - gap - size[0] };
    let y = cursor[1] - size[1] / 2;
    [clamp_start(x, size[0], area.left, area.right), clamp_start(y, size[1], area.top, area.bottom)]
}

/// Keeps `[start, start + len]` inside `[low, high]`, preferring the low edge when it can't fit.
fn clamp_start(start: i32, len: i32, low: i32, high: i32) -> i32 {
    start.min(high - len).max(low)
}

/// Whether Path of Exile 2 is the foreground window.
pub fn game_in_front() -> bool {
    #[cfg(windows)]
    return win::game_in_front();
    #[cfg(not(windows))]
    false
}

/// Whether clipboard text is an item copied from the game (or a trade site in the same format).
pub fn looks_like_item(text: &str) -> bool {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let Some(first) = lines.next() else { return false };
    let second = lines.next().unwrap_or_default();
    first.starts_with("Item Class:") && second.starts_with("Rarity:") || first.starts_with("Rarity:")
}

/// The game's window: a `PathOfExile*.exe` process whose title names Path of Exile 2, so a
/// running Path of Exile 1 client is left alone.
fn is_game_window(exe_name: &str, title: &str) -> bool {
    exe_name.to_ascii_lowercase().starts_with("pathofexile") && title.contains("Path of Exile 2")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_copied_items() {
        assert!(looks_like_item("Item Class: Rings\nRarity: Rare\nStorm Loop\nPrismatic Ring\n--------\n"));
        assert!(looks_like_item("Rarity: Unique\nMaligaro's Virtuosity\nFine Bracers"));
        assert!(!looks_like_item("Item Class: Rings"));
        assert!(!looks_like_item("https://www.pathofexile.com/trade2"));
        assert!(!looks_like_item(""));
    }

    #[test]
    fn places_the_overlay_beside_the_cursor() {
        let area = Monitor { left: 0, top: 0, right: 1920, bottom: 1040, scale: 1.0 };
        assert_eq!(place_overlay([500, 500], [400, 600], &area), [532, 200]);
        assert_eq!(place_overlay([1700, 500], [400, 600], &area), [1268, 200]);
        assert_eq!(place_overlay([500, 100], [400, 600], &area), [532, 0]);
        assert_eq!(place_overlay([500, 1000], [400, 600], &area), [532, 440]);
        assert_eq!(place_overlay([500, 500], [400, 2000], &area), [532, 0]);
        let second = Monitor { left: 1920, top: 0, right: 3840, bottom: 2120, scale: 2.0 };
        assert_eq!(place_overlay([2000, 500], [800, 1200], &second), [2064, 0]);
    }

    #[test]
    fn matches_only_the_poe2_client() {
        assert!(is_game_window("PathOfExileSteam.exe", "Path of Exile 2"));
        assert!(is_game_window("PathOfExile_x64.exe", "Path of Exile 2"));
        assert!(!is_game_window("PathOfExile.exe", "Path of Exile"));
        assert!(!is_game_window("chrome.exe", "Path of Exile 2 - poe.ninja"));
    }
}
