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
    validate_source_semantics(&source_type, &config)
        .unwrap_or_else(|e| panic!("expected {source_type} config to be accepted ({e}): {config}"))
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
