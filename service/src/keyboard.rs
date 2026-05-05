use crate::State;
use crossterm::event::{self, Event, KeyCode};
use std::sync::mpsc::Sender;
use std::time::Duration;

pub fn watch(tx: Sender<State>) {
    eprintln!("1=Available 2=Idle 3=Busy 4=InMeeting 5=Offline");
    crossterm::terminal::enable_raw_mode().ok();
    loop {
        if event::poll(Duration::from_millis(200)).unwrap_or(false) {
            if let Ok(Event::Key(k)) = event::read() {
                let state = match k.code {
                    KeyCode::Char('1') => State::Available,
                    KeyCode::Char('2') => State::Idle,
                    KeyCode::Char('3') => State::Busy,
                    KeyCode::Char('4') => State::InMeeting,
                    KeyCode::Char('5') => State::Offline,
                    _ => continue,
                };
                let _ = tx.send(state);
            }
        }
    }
}
