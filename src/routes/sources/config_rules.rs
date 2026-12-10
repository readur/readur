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
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn webdav() -> Value {
        json!({
            "server_url": "https://dav.example.com", "username": "alice", "password": "pw",
            "watch_folders": ["/Documents"], "file_extensions": ["pdf"],
            "auto_sync": true, "sync_interval_minutes": 60, "server_type": "nextcloud"
        })
    }

    fn s3() -> Value {
        json!({
            "bucket_name": "docs", "region": "us-east-1", "access_key_id": "AK", "secret_access_key": "SK",
            "endpoint_url": null, "prefix": null, "watch_folders": ["documents/"], "file_extensions": ["pdf"],
            "auto_sync": true, "sync_interval_minutes": 60
        })
    }

    fn local() -> Value {
        json!({
            "watch_folders": ["/data"], "file_extensions": ["pdf"], "auto_sync": true,
            "sync_interval_minutes": 60, "recursive": true, "follow_symlinks": false
        })
    }

    fn with(mut base: Value, key: &str, value: Value) -> Value {
        base[key] = value;
        base
    }

    fn rejected(source_type: SourceType, config: Value) {
        assert!(
            validate_source_semantics(&source_type, &config).is_err(),
            "expected {source_type} config to be rejected: {config}"
        );
    }

    fn accepted(source_type: SourceType, config: Value) -> Value {
        validate_source_semantics(&source_type, &config).unwrap_or_else(|e| {
            panic!("expected {source_type} config to be accepted ({e}): {config}")
        })
    }

    #[test]
    fn auto_sync_interval_must_be_within_the_form_range() {
        for (source_type, base) in [
            (SourceType::WebDAV, webdav()),
            (SourceType::S3, s3()),
            (SourceType::LocalFolder, local()),
        ] {
            for interval in [14, 1441, 0, -5] {
                rejected(
                    source_type,
                    with(base.clone(), "sync_interval_minutes", json!(interval)),
                );
            }
            for interval in [MIN_SYNC_INTERVAL_MINUTES, MAX_SYNC_INTERVAL_MINUTES] {
                accepted(
                    source_type,
                    with(base.clone(), "sync_interval_minutes", json!(interval)),
                );
            }
            let manual = with(
                with(base.clone(), "auto_sync", json!(false)),
                "sync_interval_minutes",
                json!(0),
            );
            accepted(source_type, manual);
        }
    }

    #[test]
    fn watch_folder_and_extension_lists_are_bounded() {
        let folders: Vec<String> = (0..=MAX_WATCH_FOLDERS).map(|i| format!("/f{i}")).collect();
        let extensions: Vec<String> = (0..=MAX_FILE_EXTENSIONS).map(|i| format!("e{i}")).collect();
        for (source_type, base) in [
            (SourceType::WebDAV, webdav()),
            (SourceType::S3, s3()),
            (SourceType::LocalFolder, local()),
        ] {
            rejected(
                source_type,
                with(base.clone(), "watch_folders", json!(folders)),
            );
            rejected(
                source_type,
                with(
                    base.clone(),
                    "watch_folders",
                    json!(["a".repeat(MAX_WATCH_FOLDER_CHARS + 1)]),
                ),
            );
            rejected(
                source_type,
                with(base.clone(), "file_extensions", json!(extensions)),
            );
            rejected(
                source_type,
                with(
                    base.clone(),
                    "file_extensions",
                    json!(["e".repeat(MAX_FILE_EXTENSION_CHARS + 1)]),
                ),
            );
            accepted(
                source_type,
                with(
                    base.clone(),
                    "watch_folders",
                    json!(folders[..MAX_WATCH_FOLDERS]),
                ),
            );
            accepted(
                source_type,
                with(
                    base.clone(),
                    "watch_folders",
                    json!(["a".repeat(MAX_WATCH_FOLDER_CHARS)]),
                ),
            );
            accepted(
                source_type,
                with(
                    base.clone(),
                    "file_extensions",
                    json!(extensions[..MAX_FILE_EXTENSIONS]),
                ),
            );
        }
    }

    #[test]
    fn webdav_requires_server_username_and_folder_and_a_known_server_type() {
        rejected(SourceType::WebDAV, with(webdav(), "server_url", json!("")));
        rejected(
            SourceType::WebDAV,
            with(webdav(), "server_url", json!("   ")),
        );
        rejected(
            SourceType::WebDAV,
            with(webdav(), "server_url", json!("ftp://dav.example.com")),
        );
        rejected(
            SourceType::WebDAV,
            with(webdav(), "server_url", json!("/relative/path")),
        );
        rejected(SourceType::WebDAV, with(webdav(), "username", json!("")));
        rejected(SourceType::WebDAV, with(webdav(), "username", json!("  ")));
        rejected(
            SourceType::WebDAV,
            with(webdav(), "watch_folders", json!([])),
        );
        rejected(
            SourceType::WebDAV,
            with(webdav(), "server_type", json!("evil")),
        );
        for server_type in [
            json!("nextcloud"),
            json!("owncloud"),
            json!("generic"),
            Value::Null,
        ] {
            accepted(
                SourceType::WebDAV,
                with(webdav(), "server_type", server_type),
            );
        }
        for url in [
            "dav.example.com",
            "Https://dav.example.com",
            "HTTP://dav.example.com",
        ] {
            accepted(SourceType::WebDAV, with(webdav(), "server_url", json!(url)));
        }
    }

    #[test]
    fn webdav_allows_an_empty_password() {
        accepted(SourceType::WebDAV, with(webdav(), "password", json!("")));
    }

    #[test]
    fn s3_requires_bucket_credentials_and_folder() {
        rejected(SourceType::S3, with(s3(), "bucket_name", json!("")));
        rejected(SourceType::S3, with(s3(), "bucket_name", json!(" ")));
        rejected(SourceType::S3, with(s3(), "access_key_id", json!("")));
        rejected(SourceType::S3, with(s3(), "secret_access_key", json!("")));
        rejected(SourceType::S3, with(s3(), "watch_folders", json!([])));
    }

    #[test]
    fn unknown_keys_are_dropped_and_known_values_kept() {
        for (source_type, base) in [
            (SourceType::WebDAV, webdav()),
            (SourceType::S3, s3()),
            (SourceType::LocalFolder, local()),
        ] {
            let normalized = accepted(source_type, with(base.clone(), "junk", json!("x")));
            assert!(normalized.get("junk").is_none(), "{normalized}");
            let mut expected = base.as_object().unwrap().clone();
            for (key, value) in normalized.as_object().unwrap() {
                match expected.remove(key) {
                    Some(original) => assert_eq!(&original, value, "{source_type} {key}"),
                    // Optional fields the input left out come back as null.
                    None => assert!(value.is_null(), "{source_type} {key} = {value}"),
                }
            }
            assert!(expected.is_empty(), "{source_type} lost keys: {expected:?}");
        }
    }

    #[test]
    fn secrets_survive_normalization() {
        let normalized = accepted(SourceType::WebDAV, webdav());
        assert_eq!(normalized["password"], json!("pw"));
        let normalized = accepted(SourceType::S3, s3());
        assert_eq!(normalized["secret_access_key"], json!("SK"));
    }

    #[test]
    fn names_are_trimmed_required_and_bounded() {
        assert_eq!(validate_source_name("  Docs  ").unwrap(), "Docs");
        assert!(validate_source_name("").is_err());
        assert!(validate_source_name("   ").is_err());
        assert!(validate_source_name(&"n".repeat(MAX_SOURCE_NAME_CHARS + 1)).is_err());
        assert!(validate_source_name(&"n".repeat(MAX_SOURCE_NAME_CHARS)).is_ok());
        // Characters, not bytes.
        assert!(validate_source_name(&"é".repeat(MAX_SOURCE_NAME_CHARS)).is_ok());
    }

    #[test]
    fn list_caps_apply_to_any_config_shape() {
        let folders: Vec<String> = (0..=MAX_WATCH_FOLDERS).map(|i| format!("/f{i}")).collect();
        assert!(check_config_list_caps(&json!({ "watch_folders": folders })).is_err());
        assert!(check_config_list_caps(
            &json!({ "file_extensions": ["e".repeat(MAX_FILE_EXTENSION_CHARS + 1)] })
        )
        .is_err());
        assert!(check_config_list_caps(&json!({ "watch_folders": [] })).is_ok());
        assert!(check_config_list_caps(&json!({})).is_ok());
        assert!(check_config_list_caps(&json!({ "watch_folders": "not a list" })).is_ok());
    }
}
