//! Terminal event handling.
//!
//! Bridges events emitted by `alacritty_terminal` (new output, title changes,
//! exit, …) into an `mpsc` channel that the UI can consume.

use std::sync::mpsc::Sender;

use alacritty_terminal::event::{Event, EventListener};

/// Forwards terminal events to an `mpsc` channel.
#[derive(Clone)]
pub struct TerminalEventProxy(Sender<Event>);

impl TerminalEventProxy {
    pub fn new(sender: Sender<Event>) -> Self {
        Self(sender)
    }
}

impl EventListener for TerminalEventProxy {
    fn send_event(&self, event: Event) {
        let _ = self.0.send(event);
    }
}
