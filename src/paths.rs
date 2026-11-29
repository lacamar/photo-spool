use std::env;
use std::path::PathBuf;

pub const APP_NAME: &str = "photo-spool";

fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

fn xdg(var: &str, fallback: &[&str]) -> PathBuf {
    match env::var_os(var).filter(|v| !v.is_empty()) {
        Some(v) => PathBuf::from(v),
        None => fallback.iter().fold(home(), |p, c| p.join(c)),
    }
}

pub fn data_home() -> PathBuf {
    xdg("XDG_DATA_HOME", &[".local", "share"]).join(APP_NAME)
}

pub fn cache_home() -> PathBuf {
    xdg("XDG_CACHE_HOME", &[".cache"]).join(APP_NAME)
}

/// "v2" is the cache format version; bump it when the cached bytes change shape.
pub fn thumbnail_cache_dir() -> PathBuf {
    cache_home().join("thumbnails").join("v2")
}

pub fn theme_file() -> PathBuf {
    xdg("XDG_CONFIG_HOME", &[".config"])
        .join(APP_NAME)
        .join("theme.json")
}

pub fn db_path() -> PathBuf {
    data_home().join("data.db")
}

pub fn staging_dir() -> PathBuf {
    data_home().join("staging")
}

pub fn default_library_root() -> PathBuf {
    xdg("XDG_PICTURES_DIR", &["Pictures"])
}

pub fn runtime_dir() -> PathBuf {
    match env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()) {
        Some(v) => PathBuf::from(v),
        None => PathBuf::from(format!("/run/user/{}", unsafe { libc::getuid() })),
    }
}

pub fn ensure_dirs() -> std::io::Result<()> {
    std::fs::create_dir_all(data_home())
}
