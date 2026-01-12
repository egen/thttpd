//! Test harness for thttpd integration tests.
//!
//! Provides utilities for starting/stopping the server and creating test fixtures.

pub mod fixtures;

use std::io::{BufRead, BufReader};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU16, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// Starting port for test servers. Each test gets a unique port.
static NEXT_PORT: AtomicU16 = AtomicU16::new(10000);

/// Get the next available port for a test server.
fn next_port() -> u16 {
    NEXT_PORT.fetch_add(1, Ordering::SeqCst)
}

/// Find the thttpd binary relative to the test crate.
fn find_thttpd_binary() -> PathBuf {
    // The test crate is in tests/integration/, so thttpd binary is at ../../thttpd
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let binary = manifest_dir
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("thttpd");

    if !binary.exists() {
        panic!(
            "thttpd binary not found at {:?}. Run 'make' in the project root first.",
            binary
        );
    }

    binary
}

/// Configuration options for the test server.
#[derive(Default)]
pub struct ServerConfig {
    /// CGI pattern (e.g., "**.cgi")
    pub cgi_pattern: Option<String>,
    /// Enable virtual hosting
    pub vhost: bool,
    /// Custom charset
    pub charset: Option<String>,
}

/// A running thttpd server instance for testing.
pub struct TestServer {
    process: Child,
    port: u16,
    web_root: TempDir,
    base_url: String,
}

impl TestServer {
    /// Start a new test server with default configuration.
    pub fn new() -> Self {
        Self::with_config(ServerConfig::default())
    }

    /// Start a new test server with custom configuration.
    pub fn with_config(config: ServerConfig) -> Self {
        let port = next_port();
        let web_root = TempDir::new().expect("Failed to create temp directory");
        let binary = find_thttpd_binary();

        // Make the web root world-readable (required by thttpd)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(web_root.path(), std::fs::Permissions::from_mode(0o755))
                .expect("Failed to set web root permissions");
        }

        let mut cmd = Command::new(&binary);
        cmd.arg("-D") // Debug mode (don't daemonize)
            .arg("-p")
            .arg(port.to_string())
            .arg("-d")
            .arg(web_root.path())
            .arg("-l")
            .arg("/dev/stderr") // Log to stderr for debugging
            .arg("-nos") // Don't check symlinks (simplifies testing)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if let Some(ref cgi_pattern) = config.cgi_pattern {
            cmd.arg("-c").arg(cgi_pattern);
        }

        if config.vhost {
            cmd.arg("-v");
        }

        if let Some(ref charset) = config.charset {
            cmd.arg("-T").arg(charset);
        }

        let process = cmd.spawn().expect("Failed to start thttpd");

        let server = TestServer {
            process,
            port,
            web_root,
            base_url: format!("http://127.0.0.1:{}", port),
        };

        // Wait for server to be ready
        server.wait_for_ready(Duration::from_secs(5));

        server
    }

    /// Wait for the server to accept connections.
    fn wait_for_ready(&self, timeout: Duration) {
        let start = Instant::now();
        let addr = format!("127.0.0.1:{}", self.port);

        while start.elapsed() < timeout {
            if TcpStream::connect(&addr).is_ok() {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }

        panic!(
            "Server failed to start within {:?} on port {}",
            timeout, self.port
        );
    }

    /// Get the base URL for this server.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Get the full URL for a path.
    pub fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// Get the port this server is running on.
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Get the web root directory path.
    pub fn web_root(&self) -> &Path {
        self.web_root.path()
    }

    /// Get stderr output from the server (useful for debugging).
    pub fn stderr_output(&mut self) -> Option<String> {
        self.process.stderr.take().map(|stderr| {
            let reader = BufReader::new(stderr);
            reader
                .lines()
                .filter_map(|l| l.ok())
                .collect::<Vec<_>>()
                .join("\n")
        })
    }
}

impl Default for TestServer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        // Kill the server process
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// Create a blocking HTTP client configured for testing.
pub fn http_client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none()) // Don't follow redirects
        .timeout(Duration::from_secs(10))
        .build()
        .expect("Failed to create HTTP client")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_starts_and_stops() {
        let server = TestServer::new();
        assert!(server.port() >= 10000);
        assert!(server.web_root().exists());
        // Server should stop when dropped
    }
}
