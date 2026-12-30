use crate::state::Client;
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const CLOCKS_MAY_DIFFER_BY: Duration = Duration::from_secs(5);

pub fn newest_since(logs: &Path, client: Client, started_at: SystemTime) -> Option<PathBuf> {
    let earliest = started_at
        .checked_sub(CLOCKS_MAY_DIFFER_BY)
        .unwrap_or(SystemTime::UNIX_EPOCH);
    fs::read_dir(logs)
        .ok()?
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| belongs_to(name, client))
        })
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            let created = metadata.created().or_else(|_| metadata.modified()).ok()?;
            Some((created, entry.path()))
        })
        .filter(|(created, _)| *created >= earliest)
        .max()
        .map(|(_, log)| log)
}

fn belongs_to(file_name: &str, client: Client) -> bool {
    let client_part = match client {
        Client::Player => "_Player_",
        Client::Studio => "_Studio_",
    };
    file_name.ends_with(".log") && file_name.contains(client_part)
}

pub fn recent_joins(logs: &Path) -> std::io::Result<Vec<(u64, i64)>> {
    let mut files = fs::read_dir(logs)?
        .flatten()
        .filter_map(|entry| {
            if !entry.file_type().ok()?.is_file()
                || !belongs_to(entry.file_name().to_str()?, Client::Player)
            {
                return None;
            }
            Some((entry.metadata().ok()?.modified().ok()?, entry.path()))
        })
        .collect::<Vec<_>>();
    files.sort_unstable_by(|a, b| b.cmp(a));
    let mut joins = Vec::new();
    for (modified, path) in files.into_iter().take(50) {
        let Ok(mut file) = fs::File::open(path) else {
            continue;
        };
        let Ok(meta) = file.metadata() else { continue };
        const LIMIT: u64 = 4 * 1024 * 1024;
        let mut bytes = Vec::new();
        if file
            .seek(SeekFrom::Start(meta.len().saturating_sub(LIMIT)))
            .is_err()
            || file.take(LIMIT).read_to_end(&mut bytes).is_err()
        {
            continue;
        }
        let fallback = modified
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        for bytes in bytes.rsplit(|b| *b == b'\n') {
            if bytes.len() > 4096 {
                continue;
            }
            let Ok(line) = std::str::from_utf8(bytes) else {
                continue;
            };
            if let Some(join) = joined_place(line, fallback) {
                joins.push(join);
            }
        }
    }
    joins.sort_by_key(|&(_, time)| std::cmp::Reverse(time));
    let mut seen = HashSet::new();
    joins.retain(|&(place, _)| seen.insert(place));
    joins.truncate(50);
    Ok(joins)
}

fn joined_place(line: &str, fallback: i64) -> Option<(u64, i64)> {
    let (prefix, join) = line.split_once("[FLog::Output] ! Joining game '")?;
    if prefix.contains(['[', '\0']) {
        return None;
    }
    let (_, rest) = join.split_once("' place ")?;
    let place = rest.split_whitespace().next()?.parse::<u64>().ok()?;
    let time = prefix
        .split(',')
        .next()
        .and_then(|stamp| gtk::glib::DateTime::from_iso8601(stamp.trim(), None).ok())
        .map_or(fallback, |stamp| stamp.to_unix());
    (place != 0).then_some((place, time))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_player_joins_newest_first_once_per_place() {
        let root = std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str());
        fs::create_dir_all(&root).unwrap();
        let line = |s: u8, id: u64| {
            format!(
                "2026-01-01T00:00:0{s}.000Z,1 [FLog::Output] ! Joining game 'job' place {id} at 127.0.0.1\n"
            )
        };
        fs::write(
            root.join("a_Player_test.log"),
            [line(1, 1), line(2, 2), line(3, 1), line(4, 0)].concat(),
        )
        .unwrap();
        fs::write(root.join("b_Player_test.log"), line(5, 3)).unwrap();
        fs::write(root.join("b_Studio_test.log"), line(6, 4)).unwrap();
        fs::write(
            root.join("c_Player_test.log"),
            format!("[BloxstrapRPC] {}", line(7, 9)),
        )
        .unwrap();
        let joins = recent_joins(&root).unwrap();
        fs::remove_dir_all(root).unwrap();
        assert_eq!(joins, [(3, 1767225605), (1, 1767225603), (2, 1767225602)]);
    }

    #[test]
    fn picks_the_log_of_the_client_that_just_started() {
        let logs = std::env::temp_dir().join(format!("xylarblox-logs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&logs);
        fs::create_dir_all(&logs).unwrap();
        let player = "0.702.0.7020923_20261227T185512Z_Player_1A2B3_last.log";
        for name in [
            player,
            "0.702.0.7020923_20261227T185512Z_Studio_1A2B3_last.log",
            "RobloxPlayerInstaller_1A2B3.log",
        ] {
            fs::write(logs.join(name), "").unwrap();
        }

        let now = SystemTime::now();
        assert_eq!(
            newest_since(&logs, Client::Player, now),
            Some(logs.join(player))
        );
        let later = now + Duration::from_secs(60);
        assert_eq!(newest_since(&logs, Client::Player, later), None);
        assert_eq!(newest_since(&logs.join("none"), Client::Player, now), None);
        fs::remove_dir_all(logs).unwrap();
    }
}
