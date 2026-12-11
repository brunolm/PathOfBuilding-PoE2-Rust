//! The hotkey: a key with modifiers, written like `Shift+C` or `Ctrl+Alt+F5`.

use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hotkey {
    /// Windows virtual-key code.
    pub key: u16,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Default for Hotkey {
    /// Shift+C.
    fn default() -> Self {
        Self { key: b'C' as u16, ctrl: false, shift: true, alt: false }
    }
}

impl Hotkey {
    /// Whether the held modifiers are exactly the hotkey's.
    pub(crate) fn modifiers_match(&self, ctrl: bool, shift: bool, alt: bool) -> bool {
        self.ctrl == ctrl && self.shift == shift && self.alt == alt
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseHotkeyError(String);

impl fmt::Display for ParseHotkeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a hotkey: '{}' (expected e.g. Shift+C or Ctrl+Alt+F5)", self.0)
    }
}

impl std::error::Error for ParseHotkeyError {}

impl FromStr for Hotkey {
    type Err = ParseHotkeyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || ParseHotkeyError(text.to_string());
        let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let key = key_code(parts.pop().ok_or_else(error)?).ok_or_else(error)?;
        let mut hotkey = Hotkey { key, ctrl: false, shift: false, alt: false };
        for part in parts {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => hotkey.ctrl = true,
                "shift" => hotkey.shift = true,
                "alt" => hotkey.alt = true,
                _ => return Err(error()),
            }
        }
        Ok(hotkey)
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (held, name) in [(self.ctrl, "Ctrl+"), (self.shift, "Shift+"), (self.alt, "Alt+")] {
            if held {
                f.write_str(name)?;
            }
        }
        match self.key {
            k @ (0x30..=0x39 | 0x41..=0x5A) => write!(f, "{}", k as u8 as char),
            k @ 0x70..=0x87 => write!(f, "F{}", k - 0x6F),
            k => write!(f, "VK{k}"),
        }
    }
}

/// Letters, digits and F1-F24.
fn key_code(name: &str) -> Option<u16> {
    let upper = name.to_ascii_uppercase();
    if let [c] = upper.as_bytes()
        && c.is_ascii_alphanumeric()
    {
        return Some(*c as u16);
    }
    let n: u16 = upper.strip_prefix('F')?.parse().ok()?;
    (1..=24).contains(&n).then_some(0x6F + n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints() {
        for text in ["Shift+C", "Ctrl+Alt+F5", "Ctrl+Shift+Alt+D", "F12", "Alt+7"] {
            assert_eq!(text.parse::<Hotkey>().unwrap().to_string(), text);
        }
        assert_eq!("shift + c".parse::<Hotkey>().unwrap(), Hotkey::default());
        assert!("Shift+".parse::<Hotkey>().is_err());
        assert!("Hyper+C".parse::<Hotkey>().is_err());
        assert!("F25".parse::<Hotkey>().is_err());
    }

    #[test]
    fn needs_the_exact_modifiers() {
        let hotkey = Hotkey::default();
        assert!(hotkey.modifiers_match(false, true, false));
        assert!(!hotkey.modifiers_match(true, true, false));
        assert!(!hotkey.modifiers_match(false, false, false));
    }
}
