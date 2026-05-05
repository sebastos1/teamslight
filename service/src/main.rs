#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod usb;

#[cfg(windows)]
mod teams;

#[cfg(unix)]
mod keyboard;

use anyhow::Result;
use std::sync::mpsc;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Available,
    Idle,
    Busy,
    InMeeting,
    Offline,
}

impl State {
    pub fn as_byte(self) -> u8 {
        match self {
            State::Available => b'A',
            State::Idle => b'I',
            State::Busy => b'B',
            State::InMeeting => b'M',
            State::Offline => b'O',
        }
    }
}

fn main() -> Result<()> {
    let (tx, rx) = mpsc::channel::<State>();

    // reads teams log file to see user presence
    #[cfg(windows)]
    {
        let tx = tx.clone();
        std::thread::spawn(move || teams::watch(&tx));
    }

    // just update on keyboard input
    #[cfg(unix)]
    std::thread::spawn(move || keyboard::watch(tx));

    let mut last_sent: Option<State> = None;
    loop {
        let mut port = match usb::find_and_open() {
            Ok(port) => {
                eprintln!("connected to ESP");
                port
            }
            Err(err) => {
                eprintln!("no ESP: {err}");
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
        };

        loop {
            let state = match rx.recv_timeout(Duration::from_secs(1)) {
                Ok(state) => state,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
            };

            // dont resend if no new state
            if Some(state) == last_sent {
                continue;
            }

            if let Err(e) = usb::send(&mut port, state) {
                eprintln!("write failed: {e}");
                break;
            }

            last_sent = Some(state);
            eprintln!("sent: {state:?}");
        }
    }
}
