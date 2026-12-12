//! Rules a source name and configuration must meet before they are stored.
//! They match the source form's checks, so a client that skips the form
//! cannot save a source the form would refuse.

use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::models::{LocalFolderSourceConfig, S3SourceConfig, SourceType, WebDAVSourceConfig};
use crate::services::webdav::WebDAVConfig;

/// Shortest automatic sync interval the scheduler is meant to run.
pub const MIN_SYNC_INTERVAL_MINUTES: i32 = 15;
/// Longest automatic sync interval: one day.
pub const MAX_SYNC_INTERVAL_MINUTES: i32 = 1440;
pub const MAX_SOURCE_NAME_CHARS: usize = 255;
pub const MAX_WATCH_FOLDERS: usize = 100;
pub const MAX_WATCH_FOLDER_CHARS: usize = 1024;
pub const MAX_FILE_EXTENSIONS: usize = 100;
pub const MAX_FILE_EXTENSION_CHARS: usize = 32;

/// WebDAV server types the source form offers.
const WEBDAV_SERVER_TYPES: [&str; 3] = ["nextcloud", "owncloud", "generic"];

/// The trimmed source name, if it is non-empty and short enough.
pub fn validate_source_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("Source name is required".into());
    }
    if trimmed.chars().count() > MAX_SOURCE_NAME_CHARS {
        return Err(format!(
            "Source name must be at most {} characters",
            MAX_SOURCE_NAME_CHARS
        ));
    }
    Ok(trimmed.to_string())
}

/// Checks `config` against the rules for its type and returns it re-serialised
/// from the typed form, so keys the type does not define are not stored.
pub fn validate_source_semantics(
    source_type: &SourceType,
    config: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    match source_type {
        SourceType::WebDAV => {
            let cfg: WebDAVSourceConfig = parse(config, "WebDAV")?;
            check_webdav(&cfg)?;
            check_common(
                &cfg.watch_folders,
                &cfg.file_extensions,
                cfg.auto_sync,
                cfg.sync_interval_minutes,
            )?;
            to_value(&cfg)
        }
        SourceType::LocalFolder => {
            // An empty folder list is refused when the folders are authorized,
            // after the role check, so it is not repeated here.
            let cfg: LocalFolderSourceConfig = parse(config, "Local Folder")?;
            check_lists(&cfg.watch_folders, &cfg.file_extensions)?;
            check_interval(cfg.auto_sync, cfg.sync_interval_minutes)?;
            to_value(&cfg)
        }
        SourceType::S3 => {
            let cfg: S3SourceConfig = parse(config, "S3")?;
            check_s3(&cfg)?;
            check_common(
                &cfg.watch_folders,
                &cfg.file_extensions,
                cfg.auto_sync,
                cfg.sync_interval_minutes,
            )?;
            to_value(&cfg)
        }
    }
}

/// Only the size limits on `watch_folders` and `file_extensions`, for any
/// configuration shape. Lists that are missing or not lists of strings pass;
/// parsing the typed configuration reports those.
pub fn check_config_list_caps(config: &serde_json::Value) -> Result<(), String> {
    let lists: Lists = serde_json::from_value(config.clone()).unwrap_or_default();
    check_lists(&lists.watch_folders, &lists.file_extensions)
}

#[derive(Default, Deserialize)]
struct Lists {
    #[serde(default)]
    watch_folders: Vec<String>,
    #[serde(default)]
    file_extensions: Vec<String>,
}

fn parse<T: DeserializeOwned>(config: &serde_json::Value, label: &str) -> Result<T, String> {
    serde_json::from_value(config.clone()).map_err(|_| format!("Invalid {} configuration", label))
}

fn to_value<T: Serialize>(cfg: &T) -> Result<serde_json::Value, String> {
    serde_json::to_value(cfg).map_err(|_| "Invalid source configuration".to_string())
}

fn required(value: &str, message: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(message.to_string())
    } else {
        Ok(())
    }
}

/// An empty password is allowed: anonymous WebDAV.
fn check_webdav(cfg: &WebDAVSourceConfig) -> Result<(), String> {
    required(&cfg.server_url, "Server URL is required")?;
    WebDAVConfig::validate_server_url(&cfg.server_url).map_err(|e| e.to_string())?;
    required(&cfg.username, "Username is required")?;
    if let Some(server_type) = cfg.server_type.as_deref() {
        if !WEBDAV_SERVER_TYPES.contains(&server_type) {
            return Err(format!(
                "Server type must be one of: {}",
                WEBDAV_SERVER_TYPES.join(", ")
            ));
        }
    }
    Ok(())
}

fn check_s3(cfg: &S3SourceConfig) -> Result<(), String> {
    required(&cfg.bucket_name, "Bucket name is required")?;
    required(&cfg.access_key_id, "Access key ID is required")?;
    if cfg.secret_access_key.is_empty() {
        return Err("Secret access key is required".into());
    }
    Ok(())
}

fn check_common(
    watch_folders: &[String],
    file_extensions: &[String],
    auto_sync: bool,
    sync_interval_minutes: i32,
) -> Result<(), String> {
    if watch_folders.is_empty() {
        return Err("At least one watch folder is required".into());
    }
    check_lists(watch_folders, file_extensions)?;
    check_interval(auto_sync, sync_interval_minutes)
}

fn check_lists(watch_folders: &[String], file_extensions: &[String]) -> Result<(), String> {
    check_list(
        watch_folders,
        MAX_WATCH_FOLDERS,
        MAX_WATCH_FOLDER_CHARS,
        "watch folders",
        "Watch folder",
    )?;
    check_list(
        file_extensions,
        MAX_FILE_EXTENSIONS,
        MAX_FILE_EXTENSION_CHARS,
        "file extensions",
        "File extension",
    )
}

fn check_list(
    items: &[String],
    max_items: usize,
    max_chars: usize,
    plural: &str,
    singular: &str,
) -> Result<(), String> {
    if items.len() > max_items {
        return Err(format!("At most {} {} are allowed", max_items, plural));
    }
    if items.iter().any(|item| item.chars().count() > max_chars) {
        return Err(format!(
            "{} must be at most {} characters",
            singular, max_chars
        ));
    }
    Ok(())
}

/// The interval only matters, and is only checked, when automatic sync is on.
fn check_interval(auto_sync: bool, sync_interval_minutes: i32) -> Result<(), String> {
    if auto_sync
        && !(MIN_SYNC_INTERVAL_MINUTES..=MAX_SYNC_INTERVAL_MINUTES).contains(&sync_interval_minutes)
    {
        return Err(format!(
            "Sync interval must be between {} and {} minutes",
            MIN_SYNC_INTERVAL_MINUTES, MAX_SYNC_INTERVAL_MINUTES
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "config_rules_tests.rs"]
mod tests;
