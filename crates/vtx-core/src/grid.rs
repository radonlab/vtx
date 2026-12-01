//! Terminal viewport geometry.

use alacritty_terminal::event::WindowSize;
use alacritty_terminal::grid::Dimensions;

/// Smallest allowed viewport dimension.
const MIN_SIZE: u16 = 1;
/// Largest allowed viewport dimension.
const MAX_SIZE: u16 = 2_000;

/// Visible terminal geometry: the grid size in cells plus the size of one
/// cell in physical pixels.
///
/// Scrollback is owned by `Term`'s grid, so it isn't represented here.
/// `Term::new`/`resize` only read `columns` and `screen_lines`; the cell pixel
/// size is used when reporting the size to the PTY.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalSize {
    pub lines: u16,
    pub cols: u16,
    pub cell_width: u16,
    pub cell_height: u16,
}

impl Default for TerminalSize {
    /// 80×24 cells with a fallback 8×16 px cell.
    ///
    /// The cell size is a placeholder for tests/headless use; the UI should
    /// always supply the real font metrics.
    fn default() -> Self {
        Self {
            lines: 24,
            cols: 80,
            cell_width: 8,
            cell_height: 16,
        }
    }
}

/// Line and column counts are clamped to [`MIN_SIZE`]..=[`MAX_SIZE`].
impl From<TerminalSize> for WindowSize {
    fn from(size: TerminalSize) -> Self {
        Self {
            num_lines: size.lines.clamp(MIN_SIZE, MAX_SIZE),
            num_cols: size.cols.clamp(MIN_SIZE, MAX_SIZE),
            cell_width: size.cell_width,
            cell_height: size.cell_height,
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
