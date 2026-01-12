//! Test fixture utilities for creating files, directories, and auth files.

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Create a file with the given content and permissions.
///
/// # Arguments
/// * `dir` - The directory to create the file in
/// * `name` - The file name (can include subdirectory paths)
/// * `content` - The file contents
/// * `mode` - Unix permission mode (e.g., 0o644 for rw-r--r--)
pub fn create_file(dir: &Path, name: &str, content: &str, mode: u32) -> std::io::Result<()> {
    let path = dir.join(name);

    // Create parent directories if needed
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        #[cfg(unix)]
        fs::set_permissions(parent, fs::Permissions::from_mode(0o755))?;
    }

    let mut file = File::create(&path)?;
    file.write_all(content.as_bytes())?;

    #[cfg(unix)]
    fs::set_permissions(&path, fs::Permissions::from_mode(mode))?;

    Ok(())
}

/// Create a directory with the given permissions.
///
/// # Arguments
/// * `dir` - The parent directory
/// * `name` - The directory name to create
/// * `mode` - Unix permission mode (e.g., 0o755 for rwxr-xr-x)
pub fn create_directory(dir: &Path, name: &str, mode: u32) -> std::io::Result<()> {
    let path = dir.join(name);
    fs::create_dir_all(&path)?;

    #[cfg(unix)]
    fs::set_permissions(&path, fs::Permissions::from_mode(mode))?;

    Ok(())
}

/// Create an htpasswd-style authentication file using the htpasswd binary.
///
/// The file will be named `.htpasswd` and placed in the specified directory.
///
/// # Arguments
/// * `dir` - The directory to create the auth file in
/// * `users` - List of (username, password) tuples
///
/// # Note
/// This uses the htpasswd binary from the thttpd extras directory to generate
/// proper DES crypt hashes that work with thttpd's authentication.
pub fn create_auth_file(dir: &Path, users: &[(&str, &str)]) -> std::io::Result<()> {
    let htpasswd_path = find_htpasswd_binary();
    let auth_file = dir.join(".htpasswd");

    for (i, (username, password)) in users.iter().enumerate() {
        let mut cmd = std::process::Command::new(&htpasswd_path);

        // First user creates the file (-c), subsequent users append
        if i == 0 {
            cmd.arg("-c");
        }

        cmd.arg(&auth_file).arg(username);

        // htpasswd reads password from stdin when stdin is a pipe
        cmd.stdin(std::process::Stdio::piped());
        cmd.stdout(std::process::Stdio::null());
        cmd.stderr(std::process::Stdio::null());

        let mut child = cmd.spawn()?;

        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            writeln!(stdin, "{}", password)?;
        }

        let status = child.wait()?;
        if !status.success() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("htpasswd failed for user {}", username),
            ));
        }
    }

    #[cfg(unix)]
    fs::set_permissions(&auth_file, fs::Permissions::from_mode(0o644))?;

    Ok(())
}

/// Find the htpasswd binary relative to the test crate.
fn find_htpasswd_binary() -> std::path::PathBuf {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let binary = manifest_dir
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("extras")
        .join("htpasswd");

    if !binary.exists() {
        panic!(
            "htpasswd binary not found at {:?}. Run 'make' in the project root first.",
            binary
        );
    }

    binary
}

/// Create a symbolic link.
///
/// # Arguments
/// * `dir` - The directory to create the symlink in
/// * `name` - The symlink name
/// * `target` - The target path (can be relative or absolute)
#[cfg(unix)]
pub fn create_symlink(dir: &Path, name: &str, target: &str) -> std::io::Result<()> {
    let link_path = dir.join(name);
    std::os::unix::fs::symlink(target, link_path)
}

#[cfg(not(unix))]
pub fn create_symlink(_dir: &Path, _name: &str, _target: &str) -> std::io::Result<()> {
    // Symlink tests are Unix-only
    Ok(())
}

/// Standard HTML test content.
pub const TEST_HTML: &str = "<!DOCTYPE html><html><body><h1>Test Page</h1></body></html>";

/// Standard plain text test content.
pub const TEST_TEXT: &str = "Hello, World!";

/// Standard CSS test content.
pub const TEST_CSS: &str = "body { color: black; }";

/// Standard JSON test content.
pub const TEST_JSON: &str = r#"{"key": "value"}"#;

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_create_file() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "test.html", TEST_HTML, 0o644).unwrap();

        let content = fs::read_to_string(dir.path().join("test.html")).unwrap();
        assert_eq!(content, TEST_HTML);
    }

    #[test]
    fn test_create_directory() {
        let dir = TempDir::new().unwrap();
        create_directory(dir.path(), "subdir", 0o755).unwrap();

        assert!(dir.path().join("subdir").is_dir());
    }

    #[test]
    fn test_create_auth_file() {
        let dir = TempDir::new().unwrap();
        create_auth_file(dir.path(), &[("testuser", "secret")]).unwrap();

        let content = fs::read_to_string(dir.path().join(".htpasswd")).unwrap();
        assert!(content.contains("testuser:"));
    }
}
