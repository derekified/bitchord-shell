use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const DEFAULT_INBOX: &str = "/var/lib/bitchord/Music/Inbox";
pub const DEFAULT_LIBRARY: &str = "/var/lib/bitchord/Music/Library";
pub const STAMP_FILE: &str = "/var/lib/bitchord/.library-generation";

const AUDIO_EXT: &[&str] = &["mp3", "flac", "m4a", "aac", "ogg", "wav", "aiff", "aif"];
const SIDECAR_EXT: &[&str] = &["lrc", "jpg", "jpeg", "png"];

pub fn inbox_paths() -> (PathBuf, PathBuf) {
    let inbox = std::env::var("BITCHORD_SYNC_INBOX")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_INBOX));
    let library = std::env::var("BITCHORD_SYNC_LIBRARY")
        .or_else(|_| std::env::var("BITCHORD_LIBRARY_PATH"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_LIBRARY));
    (inbox, library)
}

pub fn library_dirs() -> Vec<PathBuf> {
    let (_, library) = inbox_paths();
    let mut dirs = vec![library];
    if std::env::var_os("BITCHORD_SYNC_LIBRARY").is_none() {
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(home).join("Music"));
        }
    }
    dirs
}

pub fn promote_inbox_once() -> Result<usize, String> {
    let (inbox, library) = inbox_paths();
    fs::create_dir_all(&library).map_err(|e| e.to_string())?;
    fs::create_dir_all(&inbox).map_err(|e| e.to_string())?;
    let moved = promote_dir(&inbox, &library)?;
    if moved > 0 {
        bump_generation_stamp()?;
    }
    Ok(moved)
}

fn promote_dir(src: &Path, dst: &Path) -> Result<usize, String> {
    let mut moved = 0;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let dest = dst.join(&name);
        if path.is_dir() {
            fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
            moved += promote_dir(&path, &dest)?;
            let _ = fs::remove_dir(&path);
        } else if (is_audio(&path) || has_ext(&path, SIDECAR_EXT))
            && settled(&path)
            && !dest.exists()
        {
            fs::rename(&path, &dest).map_err(|e| e.to_string())?;
            moved += 1;
        }
    }
    Ok(moved)
}

fn settled(path: &Path) -> bool {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age.as_secs() >= 2)
}

fn bump_generation_stamp() -> Result<(), String> {
    let stamp = PathBuf::from(STAMP_FILE);
    let ms = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    fs::write(stamp, ms.to_string()).map_err(|e| e.to_string())
}

fn has_ext(path: &Path, list: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| list.iter().any(|ext| ext.eq_ignore_ascii_case(e)))
}

pub fn is_audio(path: &Path) -> bool {
    has_ext(path, AUDIO_EXT)
}
