use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const DEFAULT_INBOX: &str = "/var/lib/bitchord/Music/Inbox";
pub const DEFAULT_LIBRARY: &str = "/var/lib/bitchord/Music/Library";
pub const STAMP_FILE: &str = "/var/lib/bitchord/.library-generation";

static AUDIO_EXT: &[&str] = &[
    "mp3", "flac", "m4a", "aac", "ogg", "opus", "wav", "alac",
];

pub fn inbox_paths() -> (PathBuf, PathBuf) {
    let inbox = std::env::var("BITCHORD_SYNC_INBOX")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_INBOX));
    let library = std::env::var("BITCHORD_SYNC_LIBRARY")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_LIBRARY));
    (inbox, library)
}

pub fn promote_inbox_once() -> Result<usize, String> {
    let (inbox, library) = inbox_paths();
    fs::create_dir_all(&library).map_err(|e| e.to_string())?;
    fs::create_dir_all(&inbox).map_err(|e| e.to_string())?;
    let mut moved = 0usize;
    for entry in fs::read_dir(&inbox).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_file() && is_audio(&path) {
            let name = path.file_name().ok_or("bad name")?;
            let dest = library.join(name);
            if !dest.exists() {
                fs::rename(&path, &dest).map_err(|e| e.to_string())?;
                moved += 1;
            }
        }
    }
    if moved > 0 {
        bump_generation_stamp()?;
    }
    Ok(moved)
}

pub fn bump_generation_stamp() -> Result<(), String> {
    let stamp = PathBuf::from(STAMP_FILE);
    if let Some(parent) = stamp.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let ms = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    fs::write(stamp, ms.to_string()).map_err(|e| e.to_string())
}

fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXT.iter().any(|ext| ext.eq_ignore_ascii_case(e)))
        .unwrap_or(false)
}