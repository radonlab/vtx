//! Terminal viewport geometry.

use alacritty_terminal::event::WindowSize;
use alacritty_terminal::grid::Dimensions;

/// Visible terminal dimensions in cells.
///
/// Scrollback is owned by `Term`'s grid, so it isn't represented here.
/// `Term::new`/`resize` only read `columns` and `screen_lines`, which is all
/// the visible area needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalSize {
    pub lines: u16,
    pub cols: u16,
}

/// Cell pixel size is unknown here and only affects the PTY's reported pixel
/// dimensions, so it is sent as zero.
impl From<TerminalSize> for WindowSize {
    fn from(size: TerminalSize) -> Self {
        Self {
            num_lines: size.lines,
            num_cols: size.cols,
            cell_width: 0,
            cell_height: 0,
        }
    }
}

impl Dimensions for TerminalSize {
    fn total_lines(&self) -> usize {
        self.lines as usize
    }

    fn screen_lines(&self) -> usize {
        self.lines as usize
    }

    fn columns(&self) -> usize {
        self.cols as usize
    }
}
