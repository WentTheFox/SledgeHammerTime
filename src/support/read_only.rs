use std::path::PathBuf;

use crate::config::site::Site;

/// How long a client is told to wait when a deploy has put the app in read-only mode
pub const RETRY_AFTER_SECONDS: u32 = 5;

/// A file flag survives across requests and workers without the database, which is the thing a deploy migrates
fn flag_path() -> PathBuf {
    let config = laravel::config();

    match &config.section::<Site>().read_only_flag {
        Some(path) => PathBuf::from(path),
        None => config.app.storage_path("framework/readonly"),
    }
}

/// The long-running mode set in the environment, as opposed to the short file flag of a deploy window
pub fn is_configured() -> bool {
    laravel::config().section::<Site>().read_only
}

pub fn is_active() -> bool {
    is_configured() || flag_path().exists()
}

pub fn enable() -> std::io::Result<()> {
    let path = flag_path();
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }

    std::fs::write(path, laravel::now().timestamp().as_second().to_string())
}

pub fn disable() -> std::io::Result<()> {
    match std::fs::remove_file(flag_path()) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
