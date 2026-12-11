//! Security utilities for input validation and sanitization

use anyhow::Result;
use rand::RngExt;
use std::path::{Component, Path, PathBuf};
use tracing::{debug, warn};

/// Validate and sanitize file paths to prevent path traversal attacks
pub fn validate_and_sanitize_path(input_path: &str) -> Result<String> {
    // Check for null bytes (not allowed in file paths)
    if input_path.contains('\0') {
        return Err(anyhow::anyhow!("Path contains null bytes"));
    }

    // Check for excessively long paths
    if input_path.len() > 4096 {
        return Err(anyhow::anyhow!("Path too long (max 4096 characters)"));
    }

    // Convert to Path for normalization
    let path = Path::new(input_path);

    // Check for path traversal attempts
    for component in path.components() {
        match component {
            Component::ParentDir => {
                warn!("Path traversal attempt detected: {}", input_path);
                return Err(anyhow::anyhow!("Path traversal not allowed"));
            }
            Component::Normal(name) => {
                let name_str = name.to_string_lossy();

                // Check for dangerous file names
                if is_dangerous_filename(&name_str) {
                    return Err(anyhow::anyhow!(
                        "Potentially dangerous filename: {}",
                        name_str
                    ));
                }

                // Check for control characters. Newline and tab stay allowed
                // here only so stored files whose recorded names contain them
                // (allowed by older releases) can still be read and deleted;
                // new filenames are rejected by `validate_filename`.
                for ch in name_str.chars() {
                    if ch.is_control() && ch != '\n' && ch != '\t' {
                        return Err(anyhow::anyhow!("Filename contains control characters"));
                    }
                }
            }
            _ => {} // Allow root, current dir, and prefix components
        }
    }

    // Normalize the path to remove redundant components
    let normalized = normalize_path(path);
    Ok(normalized.to_string_lossy().to_string())
}

/// Validate filename for document storage
pub fn validate_filename(filename: &str) -> Result<String> {
    // Basic length check
    if filename.is_empty() {
        return Err(anyhow::anyhow!("Filename cannot be empty"));
    }

    if filename.len() > 255 {
        return Err(anyhow::anyhow!("Filename too long (max 255 characters)"));
    }

    // Check for null bytes
    if filename.contains('\0') {
        return Err(anyhow::anyhow!("Filename contains null bytes"));
    }

    // Check for path separators (filenames should not contain them)
    if filename.contains('/') || filename.contains('\\') {
        return Err(anyhow::anyhow!("Filename cannot contain path separators"));
    }

    // Check for control characters (including newline and tab, which would
    // otherwise end up in logs, headers and storage keys)
    if filename.chars().any(char::is_control) {
        return Err(anyhow::anyhow!("Filename contains control characters"));
    }

    // Check for dangerous patterns
    if is_dangerous_filename(filename) {
        return Err(anyhow::anyhow!(
            "Potentially dangerous filename: {}",
            filename
        ));
    }

    // Sanitize the filename by replacing problematic characters
    let sanitized = sanitize_filename(filename);
    Ok(sanitized)
}

/// Check if a filename is potentially dangerous
fn is_dangerous_filename(filename: &str) -> bool {
    let filename_lower = filename.to_lowercase();

    // Windows reserved names
    let reserved_names = [
        "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
        "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
    ];

    // Check if filename (without extension) matches reserved names
    let name_without_ext = filename_lower.split('.').next().unwrap_or("");
    if reserved_names.contains(&name_without_ext) {
        return true;
    }

    // Check for suspicious patterns
    if filename_lower.starts_with('.') && filename_lower.len() > 1 {
        // Allow common hidden files but reject suspicious ones
        let allowed_hidden = [".env", ".gitignore", ".htaccess"];
        if !allowed_hidden
            .iter()
            .any(|&allowed| filename_lower.starts_with(allowed))
        {
            // Be more permissive with document files that might have dots
            if !filename_lower.contains(&['.', 'd', 'o', 'c'])
                && !filename_lower.contains(&['.', 'p', 'd', 'f'])
                && !filename_lower.contains(&['.', 't', 'x', 't'])
            {
                return true;
            }
        }
    }

    false
}

/// Sanitize filename by replacing problematic characters
fn sanitize_filename(filename: &str) -> String {
    let mut sanitized = String::new();

    for ch in filename.chars() {
        match ch {
            // Replace problematic characters with underscores
            '<' | '>' | ':' | '"' | '|' | '?' | '*' => sanitized.push('_'),
            // Allow most other characters
            _ if !ch.is_control() => sanitized.push(ch),
            // Skip control characters
            _ => {}
        }
    }

    // Trim whitespace from ends
    sanitized.trim().to_string()
}

/// Normalize a path by resolving . and .. components without filesystem access
fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Normal(_) | Component::RootDir | Component::Prefix(_) => {
                normalized.push(component);
            }
            Component::CurDir => {
                // Skip current directory references
            }
            Component::ParentDir => {
                // This should have been caught earlier, but handle it safely
                if normalized.parent().is_some() {
                    normalized.pop();
                }
                // If we can't go up, just ignore the .. component
            }
        }
    }

    normalized
}

/// Validate that a path is within the allowed base directory
pub fn validate_path_within_base(path: &str, base_dir: &str) -> Result<()> {
    let path_buf = PathBuf::from(path);
    let base_buf = PathBuf::from(base_dir);

    // Convert both paths to absolute paths for consistent comparison
    let current_dir = std::env::current_dir().unwrap_or_default();

    let absolute_base = if base_buf.is_absolute() {
        base_buf
    } else {
        current_dir.join(&base_buf)
    };

    let absolute_path = if path_buf.is_absolute() {
        path_buf
    } else {
        current_dir.join(&path_buf)
    };

    // Try to canonicalize both paths, with consistent fallback behavior
    let canonical_base = absolute_base.canonicalize().unwrap_or_else(|_| {
        // If canonicalization fails, use the absolute path through normalize_path
        normalize_path(&absolute_base)
    });

    let canonical_path = if absolute_path.exists() {
        // If the file exists, canonicalize it
        absolute_path
            .canonicalize()
            .unwrap_or_else(|_| normalize_path(&absolute_path))
    } else {
        // If file doesn't exist, try to canonicalize its parent directory and append the filename
        if let Some(parent) = absolute_path.parent() {
            if let Some(filename) = absolute_path.file_name() {
                let canonical_parent = parent
                    .canonicalize()
                    .unwrap_or_else(|_| normalize_path(parent));
                canonical_parent.join(filename)
            } else {
                normalize_path(&absolute_path)
            }
        } else {
            normalize_path(&absolute_path)
        }
    };

    // Add debug logging to diagnose path validation issues
    debug!(
        "Path validation: input_path='{}', base_dir='{}'",
        path, base_dir
    );
    debug!(
        "Path validation: absolute_path='{}', absolute_base='{}'",
        absolute_path.display(),
        absolute_base.display()
    );
    debug!(
        "Path validation: canonical_path='{}', canonical_base='{}'",
        canonical_path.display(),
        canonical_base.display()
    );
    debug!(
        "Path validation: starts_with_check={}",
        canonical_path.starts_with(&canonical_base)
    );

    if !canonical_path.starts_with(&canonical_base) {
        return Err(anyhow::anyhow!(
            "Path '{}' is not within allowed base directory '{}'",
            path,
            base_dir
        ));
    }

    Ok(())
}

/// Generate a cryptographically secure random password
///
/// Generates a password with the specified length containing:
/// - Uppercase letters (A-Z)
/// - Lowercase letters (a-z)
/// - Numbers (0-9)
/// - Special characters (!@#$%^&*-_=+)
///
/// # Arguments
/// * `length` - The desired password length (minimum 12, recommended 24+)
///
/// # Returns
/// A randomly generated password string
pub fn generate_secure_password(length: usize) -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                            abcdefghijklmnopqrstuvwxyz\
                            0123456789\
                            !@#$%^&*-_=+";

    let mut rng = rand::rng();

    (0..length)
        .map(|_| {
            let idx = rng.random_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

/// Maximum password length in bytes. bcrypt only considers the first 72 bytes,
/// so longer inputs would silently collide; reject them instead.
pub const MAX_PASSWORD_BYTES: usize = 72;
/// Minimum password length in characters.
pub const MIN_PASSWORD_CHARS: usize = 8;

/// Validate a username for a new or updated account.
///
/// Usernames end up in filesystem paths (per-user watch directories) and log
/// lines, so they are restricted to a conservative character set.
pub fn validate_account_username(username: &str) -> std::result::Result<(), &'static str> {
    if username.is_empty() || username.chars().count() > 64 {
        return Err("Username must be between 1 and 64 characters");
    }
    if username.starts_with('.') || username.contains("..") {
        return Err("Username contains invalid characters");
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '@'))
    {
        return Err("Username may only contain ASCII letters, digits, '_', '-', '.' and '@'");
    }
    Ok(())
}

/// Minimal structural email validation (one '@', a non-empty local part, a
/// domain of at least two non-empty dot-separated labels, no whitespace or
/// control characters).
pub fn validate_email(email: &str) -> std::result::Result<(), &'static str> {
    if email.len() > 254 || email.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Invalid email address");
    }
    match email.split_once('@') {
        Some((local, domain))
            if !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && domain.split('.').all(|label| !label.is_empty()) =>
        {
            Ok(())
        }
        _ => Err("Invalid email address"),
    }
}

/// Longest username, in characters, a login attempt may submit (the
/// username column is VARCHAR(255)).
pub const MAX_LOGIN_USERNAME_CHARS: usize = 255;
/// Longest password, in bytes, a login attempt may submit.
pub const MAX_LOGIN_PASSWORD_BYTES: usize = 1024;

/// Whether login credentials are short enough to look up and rate-limit.
/// Only lengths are checked, so accounts whose names predate the username
/// character rules can still sign in.
pub fn login_input_within_bounds(username: &str, password: &str) -> bool {
    password.len() <= MAX_LOGIN_PASSWORD_BYTES
        && username.chars().count() <= MAX_LOGIN_USERNAME_CHARS
}

/// Validate a password against the password policy.
pub fn validate_password(password: &str) -> std::result::Result<(), &'static str> {
    if password.chars().count() < MIN_PASSWORD_CHARS {
        return Err("Password must be at least 8 characters");
    }
    if password.len() > MAX_PASSWORD_BYTES {
        return Err("Password must be at most 72 bytes");
    }
    Ok(())
}

/// Compare two byte strings in time independent of where they differ.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

/// Sanitize a filename for use in a `Content-Disposition` header.
/// Strips characters that could enable header injection or path traversal.
pub fn content_disposition_filename(name: &str) -> String {
    let sanitized: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' ') {
                c
            } else {
                '_'
            }
        })
        .take(255)
        .collect();
    let result = sanitized.trim().to_string();
    if result.is_empty() {
        "download".to_string()
    } else {
        result
    }
}

/// MIME types that browsers may execute as active content when rendered
/// inline on our origin. These are always served as attachments.
pub fn is_active_content_mime(mime: &str) -> bool {
    let mime = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    mime.is_empty()
        // Any XML-based type (RSS, Atom, XHTML variants, ...) can carry markup
        // or stylesheets a browser will interpret.
        || mime.ends_with("+xml")
        || matches!(
            mime.as_str(),
            "text/html"
                | "text/xml"
                | "application/xml"
                | "text/xsl"
                | "text/javascript"
                | "application/javascript"
                | "application/x-javascript"
                | "application/ecmascript"
                | "text/ecmascript"
                | "application/x-shockwave-flash"
        )
}

/// MIME types a browser may render inline on our origin. Mirrors the
/// frontend's `SAFE_INLINE_MIME_TYPES` (services/contentSafety.ts); every
/// other type is served as an attachment. Parameters after `;` are ignored
/// and the comparison is case-insensitive.
pub fn is_safe_inline_mime(mime: &str) -> bool {
    let mime = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    matches!(
        mime.as_str(),
        "application/pdf"
            | "image/png"
            | "image/jpeg"
            | "image/jpg"
            | "image/gif"
            | "image/webp"
            | "image/bmp"
            | "image/tiff"
            | "text/plain"
    )
}

#[cfg(test)]
#[path = "security_tests.rs"]
mod tests;
