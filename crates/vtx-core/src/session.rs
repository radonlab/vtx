//! Terminal sessions.
//!
//! A session couples a PTY-backed shell with the shared terminal state its
//! output is parsed into, and exposes the handles needed to drive it.

use std::borrow::Cow;
use std::io::Result;
use std::sync::{Arc, mpsc};

use alacritty_terminal::event::{Event, Notify, OnResize};
use alacritty_terminal::event_loop::{EventLoop, Msg, Notifier};
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Term;
use alacritty_terminal::tty::{self, Options};

use crate::event::TerminalEventProxy;
use crate::grid::TerminalSize;
use crate::settings::AppSettings;

#[derive(Default)]
pub struct SessionConfig {
    pub app_settings: AppSettings,
    pub tty_options: Options,
    pub terminal_size: TerminalSize,
    pub window_id: u64,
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
        let pty = tty::new(
            &config.tty_options,
            config.terminal_size.into(),
            config.window_id,
        )?;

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
            false, // skip the final PTY read after the child exits
            false, // disable reference-test recording to alacritty.recording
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

    pub fn write(&self, bytes: impl Into<Cow<'static, [u8]>>) {
        self.notifier.notify(bytes);
    }

    pub fn resize(&mut self, size: TerminalSize) {
        self.notifier.on_resize(size.into());
        self.term.lock().resize(size);
    }

    pub fn scroll(&self, scroll: Scroll) {
        self.term.lock().scroll_display(scroll);
    }

    pub fn scroll_to_bottom(&self) {
        self.scroll(Scroll::Bottom);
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
    use std::time::{Duration, Instant};

    use alacritty_terminal::event::Notify;
    use alacritty_terminal::grid::Dimensions;

    use super::*;

    #[test]
    fn shell_output_to_terminal_grid() {
        let session = TerminalSession::spawn(SessionConfig {
            tty_options: Options {
                shell: Some(tty::Shell::new(
                    "bash".into(),
                    vec!["--norc".into(), "--noprofile".into()],
                )),
                ..Options::default()
            },
            ..Default::default()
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

    #[test]
    fn resize_updates_grid() {
        let mut session =
            TerminalSession::spawn(SessionConfig::default()).expect("failed to spawn terminal");

        session.resize(TerminalSize {
            lines: 30,
            cols: 100,
            ..Default::default()
        });

        let term = session.term.lock();
        assert_eq!(term.screen_lines(), 30);
        assert_eq!(term.columns(), 100);
    }
}
