use crate::State;
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Duration;

fn logs_dir() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(
        PathBuf::from(local)
            .join("Packages")
            .join("MSTeams_8wekyb3d8bbwe")
            .join("LocalCache")
            .join("Microsoft")
            .join("MSTeams")
            .join("Logs"),
    )
}

fn newest_log() -> Option<PathBuf> {
    let dir = logs_dir()?;
    std::fs::read_dir(&dir)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with("MSTeams_"))
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
        .map(|e| e.path())
}

fn classify(line: &str) -> Option<State> {
    let l = line.to_ascii_lowercase();
    if l.contains("notifycallactive")
        || l.contains("notifycallaccepted")
        || l.contains("inameeting")
    {
        return Some(State::InMeeting);
    }
    if l.contains("available") {
        return Some(State::Available);
    }
    if l.contains("busy") || l.contains("donotdistrb") || l.contains("do not disturb") {
        return Some(State::Busy);
    }
    if l.contains("away") {
        return Some(State::Idle);
    }
    if l.contains("offline") {
        return Some(State::Offline);
    }
    None
}

fn initial_state(path: &PathBuf) -> Option<State> {
    let f = File::open(path).ok()?;
    let reader = BufReader::new(f);
    let lines: Vec<String> = reader.lines().filter_map(|l| l.ok()).collect();
    lines.iter().rev().find_map(|l| classify(l))
}

pub fn watch(tx: &Sender<State>) {
    let mut current_path: Option<PathBuf> = None;
    let mut pos: u64 = 0;
    let mut last_state: Option<State> = None;

    if let Some(p) = newest_log() {
        if let Some(s) = initial_state(&p) {
            let _ = tx.send(s);
            last_state = Some(s);
        }
        pos = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        current_path = Some(p);
    }

    loop {
        if let Some(p) = newest_log() {
            if Some(&p) != current_path.as_ref() {
                current_path = Some(p.clone());
                pos = 0;
            }
        }

        if let Some(path) = &current_path {
            if let Ok(mut f) = File::open(path) {
                let len = f.metadata().map(|m| m.len()).unwrap_or(0);
                if len < pos {
                    pos = 0;
                }
                if f.seek(SeekFrom::Start(pos)).is_ok() {
                    let mut reader = BufReader::new(&mut f);
                    let mut line = String::new();
                    let mut new_state: Option<State> = None;
                    while reader.read_line(&mut line).unwrap_or(0) > 0 {
                        if let Some(s) = classify(&line) {
                            new_state = Some(s);
                        }
                        line.clear();
                    }
                    pos = f.stream_position().unwrap_or(pos);

                    if let Some(s) = new_state {
                        if Some(s) != last_state {
                            let _ = tx.send(s);
                            last_state = Some(s);
                        }
                    }
                }
            }
        }

        std::thread::sleep(Duration::from_secs(1));
    }
}
