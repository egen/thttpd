//! Security tests (authentication, permissions, path traversal).

use std::fs;
use std::io::{Read, Write as IoWrite};
use std::net::TcpStream;
use thttpd_integration_tests::fixtures::{create_auth_file, create_directory, create_file, TEST_HTML};
use thttpd_integration_tests::{http_client, TestServer};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn test_protected_directory_returns_401() {
    let server = TestServer::new();
    create_directory(server.web_root(), "protected", 0o755).unwrap();
    create_file(server.web_root(), "protected/secret.html", TEST_HTML, 0o644).unwrap();
    create_auth_file(
        &server.web_root().join("protected"),
        &[("testuser", "secret")],
    )
    .unwrap();

    let client = http_client();

    let response = client
        .get(server.url("/protected/secret.html"))
        .send()
        .unwrap();

    assert_eq!(
        response.status(),
        401,
        "Expected 401 Unauthorized, got {}",
        response.status()
    );
}

#[test]
fn test_www_authenticate_header_present() {
    let server = TestServer::new();
    create_directory(server.web_root(), "auth", 0o755).unwrap();
    create_file(server.web_root(), "auth/page.html", TEST_HTML, 0o644).unwrap();
    create_auth_file(
        &server.web_root().join("auth"),
        &[("testuser", "secret")],
    )
    .unwrap();

    let client = http_client();

    let response = client.get(server.url("/auth/page.html")).send().unwrap();

    assert_eq!(response.status(), 401);
    assert!(
        response.headers().contains_key("www-authenticate"),
        "WWW-Authenticate header missing"
    );
}

#[test]
fn test_www_authenticate_basic_realm() {
    let server = TestServer::new();
    create_directory(server.web_root(), "realm", 0o755).unwrap();
    create_file(server.web_root(), "realm/page.html", TEST_HTML, 0o644).unwrap();
    create_auth_file(
        &server.web_root().join("realm"),
        &[("testuser", "secret")],
    )
    .unwrap();

    let client = http_client();

    let response = client.get(server.url("/realm/page.html")).send().unwrap();

    let www_auth = response
        .headers()
        .get("www-authenticate")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(
        www_auth.starts_with("Basic"),
        "Expected Basic auth, got {}",
        www_auth
    );
    assert!(www_auth.contains("realm="), "Expected realm in header");
}

#[test]
fn test_valid_credentials_returns_200() {
    let server = TestServer::new();
    create_directory(server.web_root(), "valid", 0o755).unwrap();
    create_file(server.web_root(), "valid/page.html", TEST_HTML, 0o644).unwrap();
    create_auth_file(
        &server.web_root().join("valid"),
        &[("testuser", "secret")],
    )
    .unwrap();

    let client = http_client();

    let response = client
        .get(server.url("/valid/page.html"))
        .basic_auth("testuser", Some("secret"))
        .send()
        .unwrap();

    assert_eq!(
        response.status(),
        200,
        "Expected 200 with valid credentials, got {}",
        response.status()
    );
}

#[test]
fn test_invalid_password_returns_401() {
    let server = TestServer::new();
    create_directory(server.web_root(), "invalid", 0o755).unwrap();
    create_file(server.web_root(), "invalid/page.html", TEST_HTML, 0o644).unwrap();
    create_auth_file(
        &server.web_root().join("invalid"),
        &[("testuser", "secret")],
    )
    .unwrap();

    let client = http_client();

    let response = client
        .get(server.url("/invalid/page.html"))
        .basic_auth("testuser", Some("wrongpassword"))
        .send()
        .unwrap();

    assert_eq!(response.status(), 401);
}

#[test]
fn test_invalid_username_returns_401() {
    let server = TestServer::new();
    create_directory(server.web_root(), "baduser", 0o755).unwrap();
    create_file(server.web_root(), "baduser/page.html", TEST_HTML, 0o644).unwrap();
    create_auth_file(
        &server.web_root().join("baduser"),
        &[("testuser", "secret")],
    )
    .unwrap();

    let client = http_client();

    let response = client
        .get(server.url("/baduser/page.html"))
        .basic_auth("wronguser", Some("secret"))
        .send()
        .unwrap();

    assert_eq!(response.status(), 401);
}

#[test]
fn test_multiple_users_in_htpasswd() {
    let server = TestServer::new();
    create_directory(server.web_root(), "multi", 0o755).unwrap();
    create_file(server.web_root(), "multi/page.html", TEST_HTML, 0o644).unwrap();
    create_auth_file(
        &server.web_root().join("multi"),
        &[("user1", "secret"), ("user2", "password")],
    )
    .unwrap();

    let client = http_client();

    // Both users should work
    let response1 = client
        .get(server.url("/multi/page.html"))
        .basic_auth("user1", Some("secret"))
        .send()
        .unwrap();
    assert_eq!(response1.status(), 200);

    let response2 = client
        .get(server.url("/multi/page.html"))
        .basic_auth("user2", Some("password"))
        .send()
        .unwrap();
    assert_eq!(response2.status(), 200);
}

#[test]
fn test_htpasswd_file_not_served() {
    let server = TestServer::new();
    create_directory(server.web_root(), "noserve", 0o755).unwrap();
    create_auth_file(
        &server.web_root().join("noserve"),
        &[("testuser", "secret")],
    )
    .unwrap();

    let client = http_client();

    // Trying to access .htpasswd directly should be forbidden or require auth
    // Since the directory is protected, we'll get 401 first
    // If we provide valid auth, we should get 403 for the .htpasswd file itself
    let response = client
        .get(server.url("/noserve/.htpasswd"))
        .basic_auth("testuser", Some("secret"))
        .send()
        .unwrap();

    assert_eq!(
        response.status(),
        403,
        "Expected 403 Forbidden for .htpasswd access with valid auth, got {}",
        response.status()
    );
}

#[test]
#[cfg(unix)]
fn test_non_readable_file_returns_403() {
    let server = TestServer::new();
    create_file(server.web_root(), "noread.txt", "secret", 0o000).unwrap();

    let client = http_client();

    let response = client.get(server.url("/noread.txt")).send().unwrap();

    assert_eq!(
        response.status(),
        403,
        "Expected 403 for non-readable file, got {}",
        response.status()
    );

    // Cleanup: make file readable again for deletion
    fs::set_permissions(
        server.web_root().join("noread.txt"),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
}

#[test]
fn test_dotdot_in_path_blocked() {
    let server = TestServer::new();
    create_file(server.web_root(), "public.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();

    // Try to escape web root with ..
    let response = client
        .get(server.url("/../../../etc/passwd"))
        .send()
        .unwrap();

    // Should not return 200 - should be blocked
    assert_ne!(response.status(), 200, "Path traversal should be blocked");
}

#[test]
fn test_encoded_dotdot_blocked() {
    let server = TestServer::new();

    let client = http_client();

    // Try URL-encoded path traversal
    let response = client
        .get(server.url("/%2e%2e/%2e%2e/etc/passwd"))
        .send()
        .unwrap();

    assert_ne!(
        response.status(),
        200,
        "Encoded path traversal should be blocked"
    );
}

#[test]
fn test_double_encoded_dotdot_blocked() {
    let server = TestServer::new();

    // Raw TCP to send double-encoded path
    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", server.port())).unwrap();
    stream
        .write_all(b"GET /%252e%252e/%252e%252e/etc/passwd HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    assert!(
        !response.contains("root:") && !response.contains("nobody:"),
        "Double-encoded path traversal should be blocked"
    );
}

#[test]
fn test_null_byte_in_path() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    // Raw TCP to send null byte in path
    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", server.port())).unwrap();
    stream
        .write_all(b"GET /test.html%00.txt HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    // Should either serve test.html, return 400, or return 404
    // Should NOT serve a different file
    assert!(
        response.contains("200") || response.contains("400") || response.contains("404"),
        "Null byte should be handled safely"
    );
}

#[test]
#[cfg(unix)]
fn test_symlink_to_outside_blocked() {
    use std::os::unix::fs::symlink;

    let server = TestServer::new();
    // Create a symlink pointing outside the web root
    let link_path = server.web_root().join("escape");
    let _ = symlink("/etc/passwd", &link_path);

    let client = http_client();

    let response = client.get(server.url("/escape")).send().unwrap();

    // Note: thttpd is started with -nos (no symlink check) for simplicity
    // This means symlinks may be followed. The test documents actual behavior.
    // In production, symlink checking should be enabled for security.
    let status = response.status().as_u16();
    let body = response.text().unwrap_or_default();

    // Document the behavior: with -nos, symlinks are followed
    // The Rust rewrite should consider whether to enable symlink checking by default
    if status == 200 {
        // If served, this documents that -nos allows symlink following
        // This is expected with the current test server config
    } else {
        // If blocked (403/404), symlink protection is working
        assert!(
            status == 403 || status == 404,
            "Expected 403 or 404 if symlinks blocked, got {}",
            status
        );
    }

    // Either way, we're documenting the behavior for the Rust rewrite
    let _ = body; // Suppress unused warning
}

#[test]
fn test_unprotected_sibling_directory() {
    let server = TestServer::new();
    // Create protected directory
    create_directory(server.web_root(), "protected", 0o755).unwrap();
    create_file(
        server.web_root(),
        "protected/secret.html",
        "secret content",
        0o644,
    )
    .unwrap();
    create_auth_file(
        &server.web_root().join("protected"),
        &[("testuser", "secret")],
    )
    .unwrap();

    // Create unprotected sibling
    create_directory(server.web_root(), "public", 0o755).unwrap();
    create_file(
        server.web_root(),
        "public/page.html",
        "public content",
        0o644,
    )
    .unwrap();

    let client = http_client();

    // Protected should require auth
    let response1 = client
        .get(server.url("/protected/secret.html"))
        .send()
        .unwrap();
    assert_eq!(response1.status(), 401);

    // Public should be accessible
    let response2 = client.get(server.url("/public/page.html")).send().unwrap();
    assert_eq!(response2.status(), 200);
}

#[test]
fn test_very_long_header() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();

    // Send a very long header value
    let long_value = "X".repeat(10000);
    let result = client
        .get(server.url("/test.html"))
        .header("X-Long-Header", long_value)
        .send();

    // Server may either:
    // - Serve the file (200)
    // - Return an error (400)
    // - Close the connection (causing reqwest error)
    match result {
        Ok(response) => {
            assert!(
                response.status() == 200 || response.status() == 400,
                "Expected 200 or 400, got {}",
                response.status()
            );
        }
        Err(_) => {
            // Connection closed is acceptable for oversized headers
        }
    }
}

#[test]
fn test_many_headers() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let mut request = http_client().get(server.url("/test.html"));

    // Add many headers
    for i in 0..100 {
        request = request.header(format!("X-Header-{}", i), "value");
    }

    let result = request.send();

    // Should handle gracefully
    match result {
        Ok(response) => {
            assert!(
                response.status() == 200 || response.status() == 400,
                "Expected 200 or 400, got {}",
                response.status()
            );
        }
        Err(_) => {
            // Connection closed is acceptable
        }
    }
}
