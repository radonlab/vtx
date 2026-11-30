use std::io::Result;
use std::sync::{Arc, mpsc};

use alacritty_terminal::event::{Event, OnResize};
use alacritty_terminal::event_loop::{EventLoop, Msg, Notifier};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Term;
use alacritty_terminal::tty::{self, Options};

use crate::event::TerminalEventProxy;
use crate::grid::TerminalSize;
use crate::settings::AppSettings;

pub struct SessionConfig {
    pub app_settings: AppSettings,
    pub tty_options: Options,
    pub terminal_size: TerminalSize,
}

/// A running terminal session.
///
/// Holds the shared terminal state, a sender to drive the background PTY event
/// loop, and the receiver for the events it emits.
pub struct TerminalSession {
    /// Terminal state.
    pub term: Arc<FairMutex<Term<TerminalEventProxy>>>,
    /// Event notifier.
    pub notifier: Notifier,
    /// Events from the terminal: wakeups, title changes, exits, …
    pub events: mpsc::Receiver<Event>,
}

impl TerminalSession {
    pub fn spawn(config: SessionConfig) -> Result<Self> {
        let pty = tty::new(&config.tty_options, config.terminal_size.into(), 0)?;

        let (event_tx, event_rx) = mpsc::channel();
        let event_proxy = TerminalEventProxy::new(event_tx);
        let term = Arc::new(FairMutex::new(Term::new(
            config.app_settings.into(),
            &config.terminal_size,
            event_proxy.clone(),
        )));

        let event_loop = EventLoop::new(
            term.clone(),
            event_proxy,
            pty,
            false, // don't drain output after exit
            false, // don't record PTY for ref tests
        )?;
        let sender = event_loop.channel();
        let notifier = Notifier(sender);
        let _worker = event_loop.spawn();

        Ok(Self {
            term,
            notifier,
            events: event_rx,
        })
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
    fn test_echo_output() {
        use std::time::{Duration, Instant};

        use alacritty_terminal::event::Notify;

        let session = TerminalSession::spawn(SessionConfig {
            app_settings: AppSettings::default(),
            tty_options: Options {
                shell: Some(tty::Shell::new(
                    "bash".into(),
                    vec!["--norc".into(), "--noprofile".into()],
                )),
                ..Options::default()
            },
            terminal_size: TerminalSize {
                lines: 24,
                cols: 80,
            },
        })
        .expect("failed to spawn bash");

        // `$((3 * 8))` expands to 24, so the marker only appears in the command
        // output, not in the echoed command line.
        session.notifier.notify(&b"echo OUTPUT_$((3 * 8))\n"[..]);

        let expected = "OUTPUT_24";
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut output = String::new();

        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            match session.events.recv_timeout(remaining) {
                // New output was parsed into the grid; re-read and check it.
                Ok(_) => {}
                Err(_) => break,
            }

            output = {
                let term = session.term.lock();
                term.renderable_content()
                    .display_iter
                    .map(|cell| cell.cell.c)
                    .collect()
            };

            if output.contains(expected) {
                break;
            }
        }

        assert!(output.contains(expected), "output not correct: {}", output);
    }
}
