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
