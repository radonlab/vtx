use std::io::Result;
use std::sync::Arc;

use alacritty_terminal::event::{OnResize, VoidListener};
use alacritty_terminal::event_loop::{EventLoop, Msg, Notifier};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Term;
use alacritty_terminal::tty::{self, Options};

use crate::grid::TerminalSize;
use crate::settings::AppSettings;

pub struct SessionConfig {
    pub app_settings: AppSettings,
    pub tty_options: Options,
    pub terminal_size: TerminalSize,
}

/// A running terminal session.
///
/// Holds the shared terminal state and a sender for the background event loop
/// that drives the PTY.
pub struct TerminalSession {
    /// Terminal state.
    pub term: Arc<FairMutex<Term<VoidListener>>>,
    /// Event notifier.
    pub notifier: Notifier,
}

impl TerminalSession {
    pub fn spawn(config: SessionConfig) -> Result<Self> {
        let pty = tty::new(&config.tty_options, config.terminal_size.into(), 0)?;
        let listener = VoidListener;
        let listener2 = VoidListener;
        let term = Arc::new(FairMutex::new(Term::new(
            config.app_settings.into(),
            &config.terminal_size,
            listener,
        )));
        let event_loop = EventLoop::new(term.clone(), listener2, pty, false, false)?;
        let sender = event_loop.channel();
        let notifier = Notifier(sender);
        let _worker = event_loop.spawn();

        Ok(Self { term, notifier })
    }

    pub fn resize(&mut self, size: TerminalSize) -> Result<()> {
        self.notifier.on_resize(size.into());
        self.term.lock().resize(size);
        Ok(())
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = self.notifier.0.send(Msg::Shutdown);
        // Dropping JoinHandle detaches; Drop must not stall a UI frame.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spawn() {
        let config = Options::default();
        let session = TerminalSession::spawn(SessionConfig {
            app_settings: AppSettings::default(),
            tty_options: config,
            terminal_size: TerminalSize {
                lines: 24,
                cols: 80,
            },
        });
        assert!(session.is_ok());
    }
}
