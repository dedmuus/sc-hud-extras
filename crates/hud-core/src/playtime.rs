//! All-time playtime from the game's own logs: each log covers one game session, from its
//! first timestamp to its last. Only reads the start and end of each file.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde::Serialize;

use crate::gamelog::timestamp;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playtime {
    pub total_ms: i64,
    pub sessions: u32,
    /// The oldest log's first timestamp: playtime before it isn't known.
    pub since_ms: Option<i64>,
}

const EDGE: u64 = 16 * 1024;
/// A session longer than this is a broken log, not play.
const MAX_SESSION_MS: i64 = 48 * 3_600_000;

/// The first and last timestamps in a log file.
#[must_use]
pub fn span(path: &Path) -> Option<(i64, i64)> {
    let mut file = File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let mut head = Vec::new();
    (&mut file).take(EDGE).read_to_end(&mut head).ok()?;
    let mut tail = Vec::new();
    file.seek(SeekFrom::Start(len.saturating_sub(EDGE))).ok()?;
    file.read_to_end(&mut tail).ok()?;
    let first = String::from_utf8_lossy(&head).lines().find_map(timestamp)?;
    let last = String::from_utf8_lossy(&tail).lines().rev().find_map(timestamp)?;
    (last >= first).then_some((first, last))
}

/// Adds up `Game.log` and every log in `logbackups` under a channel folder.
#[must_use]
pub fn scan(channel_root: &Path) -> Playtime {
    let mut files: Vec<_> = std::fs::read_dir(channel_root.join("logbackups"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("log")))
        .collect();
    files.push(channel_root.join("Game.log"));
    let mut playtime = Playtime::default();
    for (first, last) in files.iter().filter_map(|path| span(path)) {
        let length = last - first;
        if length > MAX_SESSION_MS {
            continue;
        }
        playtime.total_ms += length;
        playtime.sessions += 1;
        playtime.since_ms = Some(playtime.since_ms.map_or(first, |since| since.min(first)));
    }
    playtime
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_up_sessions() {
        let root = std::env::temp_dir().join(format!("hud-core-playtime-{}", std::process::id()));
        std::fs::create_dir_all(root.join("logbackups")).unwrap();
        std::fs::write(
            root.join("logbackups").join("old.log"),
            "Log started\n<2026-01-01T10:00:00.000Z> a\n<2026-01-01T11:30:00.000Z> b\n",
        )
        .unwrap();
        std::fs::write(root.join("logbackups").join("notes.txt"), "<2026-01-01T00:00:00.000Z>").unwrap();
        std::fs::write(root.join("Game.log"), "<2026-02-01T10:00:00.000Z> a\n<2026-02-01T10:30:00.000Z> b").unwrap();
        let playtime = scan(&root);
        assert_eq!(playtime.total_ms, 2 * 3_600_000);
        assert_eq!(playtime.sessions, 2);
        assert_eq!(playtime.since_ms, timestamp("<2026-01-01T10:00:00.000Z>"));
        std::fs::remove_dir_all(&root).ok();
    }
}
