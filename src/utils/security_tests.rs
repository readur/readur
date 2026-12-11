use super::*;

#[test]
fn test_account_username_validation() {
    assert!(validate_account_username("alice").is_ok());
    assert!(validate_account_username("alice.smith@example").is_ok());
    assert!(validate_account_username("").is_err());
    assert!(validate_account_username("../etc").is_err());
    assert!(validate_account_username("/abs").is_err());
    assert!(validate_account_username(".hidden").is_err());
    assert!(validate_account_username("a b").is_err());
    assert!(validate_account_username(&"a".repeat(65)).is_err());
    assert!(validate_account_username("jon.fuller-1@x").is_ok());
    // Cyrillic 'а' (U+0430) would let an account impersonate "admin".
    assert!(validate_account_username("\u{430}dmin").is_err());
    assert!(validate_account_username("jörg").is_err());
}

#[test]
fn test_password_policy() {
    assert!(validate_password(&"s".repeat(5)).is_err());
    assert!(validate_password(&String::new()).is_err());
    assert!(validate_password(&"l".repeat(10)).is_ok());
    assert!(validate_password(&"x".repeat(73)).is_err());
}

#[test]
fn test_email_validation() {
    assert!(validate_email("a@b.c").is_ok());
    assert!(validate_email("nope").is_err());
    assert!(validate_email("a@b@c").is_err());
    assert!(validate_email("a @b.c").is_err());
    assert!(validate_email("a@b.co").is_ok());
    assert!(validate_email("a@b").is_err());
    assert!(validate_email("a@.b").is_err());
    assert!(validate_email("a@b.").is_err());
    assert!(validate_email("a@b..co").is_err());
}

#[test]
fn test_login_input_bounds() {
    let pw = "p".repeat(1024);
    assert!(login_input_within_bounds(&"u".repeat(255), &pw));
    assert!(!login_input_within_bounds(&"u".repeat(256), "pw"));
    // The username cap counts characters, matching the VARCHAR(255) column.
    assert!(login_input_within_bounds(&"\u{e9}".repeat(255), "pw"));
    assert!(!login_input_within_bounds(&"\u{e9}".repeat(256), "pw"));
    assert!(!login_input_within_bounds("u", &"p".repeat(1025)));
    // The password cap counts bytes.
    assert!(!login_input_within_bounds("u", &"\u{e9}".repeat(513)));
}

#[test]
fn test_constant_time_eq() {
    assert!(constant_time_eq(b"abc", b"abc"));
    assert!(!constant_time_eq(b"abc", b"abd"));
    assert!(!constant_time_eq(b"abc", b"abcd"));
}

#[test]
fn test_active_content_mime() {
    assert!(is_active_content_mime("text/html; charset=utf-8"));
    assert!(is_active_content_mime("image/svg+xml"));
    assert!(!is_active_content_mime("application/pdf"));
    assert!(!is_active_content_mime("image/png"));
    for active in [
        "application/rss+xml",
        "application/atom+xml",
        "application/vnd.wap.xhtml+xml",
        "Application/Foo+XML; charset=utf-8",
        "text/xsl",
        "application/x-javascript",
        "application/ecmascript",
        "text/ecmascript",
    ] {
        assert!(is_active_content_mime(active), "{active}");
    }
    assert!(!is_active_content_mime("text/plain"));
    assert!(!is_active_content_mime(
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
    ));
}

#[test]
fn test_sanitize_filename_drops_all_control_characters() {
    assert_eq!(sanitize_filename("a\tb\nc\rd.pdf"), "abcd.pdf");
}

#[test]
fn test_safe_inline_mime() {
    assert!(is_safe_inline_mime("application/pdf"));
    assert!(is_safe_inline_mime("image/png"));
    assert!(is_safe_inline_mime("IMAGE/JPEG; q=1"));
    assert!(is_safe_inline_mime("text/plain; charset=utf-8"));
    assert!(!is_safe_inline_mime("image/svg+xml"));
    assert!(!is_safe_inline_mime("application/rss+xml"));
    assert!(!is_safe_inline_mime("text/html"));
    assert!(!is_safe_inline_mime("application/x-javascript"));
    assert!(!is_safe_inline_mime(""));
}

#[test]
fn test_validate_filename_rejects_all_control_characters() {
    assert!(validate_filename("a\nb.pdf").is_err());
    assert!(validate_filename("a\tb.pdf").is_err());
    assert!(validate_filename("a\rb.pdf").is_err());
}

#[test]
fn test_validate_filename() {
    // Valid filenames
    assert!(validate_filename("document.pdf").is_ok());
    assert!(validate_filename("my-file_2023.docx").is_ok());
    assert!(validate_filename("report (final).txt").is_ok());

    // Invalid filenames
    assert!(validate_filename("").is_err());
    assert!(validate_filename("../etc/passwd").is_err());
    assert!(validate_filename("file\0name.txt").is_err());
    assert!(validate_filename("con.txt").is_err());
    assert!(validate_filename("file/name.txt").is_err());
}

#[test]
fn test_validate_path() {
    // Valid paths
    assert!(validate_and_sanitize_path("documents/file.pdf").is_ok());
    assert!(validate_and_sanitize_path("./uploads/document.txt").is_ok());

    // Invalid paths
    assert!(validate_and_sanitize_path("../../../etc/passwd").is_err());
    assert!(validate_and_sanitize_path("documents/../config.txt").is_err());
    assert!(validate_and_sanitize_path("file\0name.txt").is_err());
}

#[test]
fn test_sanitize_filename() {
    assert_eq!(sanitize_filename("file<>name.txt"), "file__name.txt");
    assert_eq!(sanitize_filename("  report.pdf  "), "report.pdf");
    assert_eq!(
        sanitize_filename("file:name|test.doc"),
        "file_name_test.doc"
    );
}

#[test]
fn test_validate_path_within_base() {
    use std::fs;

    // Setup test directories
    let test_base = "test_uploads_validation";
    let test_docs = format!("{}/documents", test_base);

    // Clean up any existing test directories
    fs::remove_dir_all(test_base).unwrap_or(());

    // Test 1: Neither base nor parent exists
    let result = validate_path_within_base(
        "./test_uploads_validation/documents/test.txt",
        "./test_uploads_validation",
    );
    assert!(
        result.is_ok(),
        "Should allow paths within base even when directories don't exist"
    );

    // Test 2: Base exists but parent doesn't (the problematic case)
    fs::create_dir_all(test_base).unwrap();
    let result = validate_path_within_base(
        "./test_uploads_validation/documents/test.txt",
        "./test_uploads_validation",
    );
    assert!(
        result.is_ok(),
        "Should allow subdirectory paths when base exists but parent doesn't"
    );

    // Test 3: Both base and parent exist
    fs::create_dir_all(&test_docs).unwrap();
    let result = validate_path_within_base(
        "./test_uploads_validation/documents/test.txt",
        "./test_uploads_validation",
    );
    assert!(
        result.is_ok(),
        "Should allow paths when both base and parent exist"
    );

    // Test 4: Path outside base directory should fail
    let result = validate_path_within_base("../outside.txt", "./test_uploads_validation");
    assert!(
        result.is_err(),
        "Should reject paths outside base directory"
    );

    // Test 5: Absolute paths
    let current_dir = std::env::current_dir().unwrap();
    let abs_base = current_dir.join(test_base);
    let abs_path = abs_base.join("documents/test.txt");

    let result =
        validate_path_within_base(&abs_path.to_string_lossy(), &abs_base.to_string_lossy());
    assert!(result.is_ok(), "Should handle absolute paths correctly");

    // Test 6: Mixed absolute and relative paths
    let result =
        validate_path_within_base(&abs_path.to_string_lossy(), "./test_uploads_validation");
    assert!(
        result.is_ok(),
        "Should handle mixed absolute/relative paths"
    );

    // Clean up
    fs::remove_dir_all(test_base).unwrap_or(());
}

#[test]
fn test_validate_path_within_base_traversal_attempts() {
    use std::fs;

    let test_base = "test_security_validation";
    fs::create_dir_all(test_base).unwrap_or(());

    // Test various path traversal attempts
    let traversal_attempts = vec![
        "../../../etc/passwd",
        "./test_security_validation/../../../etc/passwd",
        "test_security_validation/../outside.txt",
        "./test_security_validation/documents/../../outside.txt",
    ];

    for attempt in traversal_attempts {
        let result = validate_path_within_base(attempt, "./test_security_validation");
        assert!(
            result.is_err(),
            "Should reject path traversal attempt: {}",
            attempt
        );
    }

    // Clean up
    fs::remove_dir_all(test_base).unwrap_or(());
}

#[test]
fn test_generate_secure_password_length() {
    // Test default length
    let password = generate_secure_password(24);
    assert_eq!(
        password.len(),
        24,
        "Password should be exactly 24 characters"
    );

    // Test different lengths
    let password_12 = generate_secure_password(12);
    assert_eq!(
        password_12.len(),
        12,
        "Password should be exactly 12 characters"
    );

    let password_32 = generate_secure_password(32);
    assert_eq!(
        password_32.len(),
        32,
        "Password should be exactly 32 characters"
    );
}

#[test]
fn test_generate_secure_password_character_composition() {
    let password = generate_secure_password(100); // Use longer password for better test coverage

    // Check for uppercase letters
    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    assert!(
        has_uppercase,
        "Password should contain at least one uppercase letter"
    );

    // Check for lowercase letters
    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    assert!(
        has_lowercase,
        "Password should contain at least one lowercase letter"
    );

    // Check for digits
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    assert!(has_digit, "Password should contain at least one digit");

    // Check for special characters
    let special_chars = "!@#$%^&*-_=+";
    let has_special = password.chars().any(|c| special_chars.contains(c));
    assert!(
        has_special,
        "Password should contain at least one special character"
    );

    // Ensure all characters are from the allowed charset
    let charset = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*-_=+";
    for ch in password.chars() {
        assert!(
            charset.contains(ch),
            "Password contains invalid character: {}",
            ch
        );
    }
}
