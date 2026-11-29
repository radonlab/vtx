//! Application-wide configuration, edited in the Settings tab.

use alacritty_terminal::term::Config;
use alacritty_terminal::vte::ansi::CursorStyle;

/// Upper bound for the scrollback buffer, in lines.
///
/// Each history line costs roughly `columns × bytes per cell`; at 80 columns
/// 100,000 lines is about 120 MiB. The cap keeps a stray or hand-edited value
/// from exhausting memory, while leaving ample room above the 10,000 default.
const MAX_SCROLLBACK_LINES: u32 = 100_000;

/// User-configurable options.
///
/// Pure data model: no UI, no dependency on egui. The app layer renders and
/// edits this in its Settings tab, and `vtx-core` consumes the values when
/// building terminal sessions.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AppSettings {
    /// Terminal font size in points.
    pub font_size: u32,
    /// Scrollback buffer size in lines.
    pub scrollback_lines: u32,
    /// Whether the terminal cursor blinks.
    pub cursor_blink: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            font_size: 14,
            scrollback_lines: 10_000,
            cursor_blink: true,
        }
    }
}

impl From<AppSettings> for Config {
    /// Build a terminal config from the app settings.
    ///
    /// `font_size` is a renderer concern and has no counterpart here; the
    /// remaining fields fall back to [`Config::default`].
    fn from(settings: AppSettings) -> Self {
        Self {
            scrolling_history: settings.scrollback_lines.min(MAX_SCROLLBACK_LINES) as usize,
            default_cursor_style: CursorStyle {
                blinking: settings.cursor_blink,
                ..CursorStyle::default()
            },
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::vte::ansi::CursorShape;

    use super::*;

    #[test]
    fn converts_to_term_config() {
        let config: Config = AppSettings {
            font_size: 20,
            scrollback_lines: 1_000_000,
            cursor_blink: false,
        }
        .into();

        assert_eq!(config.scrolling_history, MAX_SCROLLBACK_LINES as usize);
        assert!(!config.default_cursor_style.blinking);
        assert_eq!(config.default_cursor_style.shape, CursorShape::Block);
    }
}
