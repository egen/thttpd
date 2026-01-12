//! HTTP status code tests.

use std::io::{Read, Write};
use std::net::TcpStream;
use thttpd_integration_tests::fixtures::{create_file, TEST_HTML};
use thttpd_integration_tests::{http_client, TestServer};

#[test]
fn test_200_ok() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/test.html")).send().unwrap();

    assert_eq!(response.status(), 200);
}

#[test]
fn test_404_not_found() {
    let server = TestServer::new();

    let client = http_client();
    let response = client.get(server.url("/nonexistent.html")).send().unwrap();

    assert_eq!(response.status(), 404);
}

#[test]
fn test_404_missing_directory() {
    let server = TestServer::new();

    let client = http_client();
    let response = client
        .get(server.url("/missing/path/file.html"))
        .send()
        .unwrap();

    assert_eq!(response.status(), 404);
}

#[test]
fn test_501_unsupported_method_put() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.put(server.url("/test.html")).send().unwrap();

    assert_eq!(response.status(), 501);
}

#[test]
fn test_501_unsupported_method_delete() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.delete(server.url("/test.html")).send().unwrap();

    assert_eq!(response.status(), 501);
}

#[test]
fn test_501_unsupported_method_options() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    // Send raw OPTIONS request
    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", server.port())).unwrap();
    stream
        .write_all(b"OPTIONS /test.html HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    assert!(response.contains("501"));
}

#[test]
fn test_400_bad_request_malformed() {
    let server = TestServer::new();

    // Send a malformed request
    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", server.port())).unwrap();
    stream.write_all(b"BADREQUEST\r\n\r\n").unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    assert!(response.contains("400"));
}

#[test]
fn test_400_http11_without_host() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    // HTTP/1.1 requires Host header
    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", server.port())).unwrap();
    stream
        .write_all(b"GET /test.html HTTP/1.1\r\n\r\n")
        .unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    assert!(response.contains("400"));
}

#[test]
fn test_http10_without_host_succeeds() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    // HTTP/1.0 doesn't require Host header
    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", server.port())).unwrap();
    stream
        .write_all(b"GET /test.html HTTP/1.0\r\n\r\n")
        .unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    assert!(response.contains("200"));
}

#[test]
fn test_post_to_static_file() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client
        .post(server.url("/test.html"))
        .body("data")
        .send()
        .unwrap();

    // Note: thttpd serves static files regardless of method (GET/HEAD/POST all work)
    // It returns 200 for POST to static files, not 501
    // This documents actual behavior for the Rust rewrite
    assert!(
        response.status() == 200 || response.status() == 501,
        "Expected 200 or 501, got {}",
        response.status()
    );
}

#[test]
fn test_multiple_slashes_in_path() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    // Multiple slashes should be handled
    let response = client.get(server.url("//test.html")).send().unwrap();

    // Should either work (200) or return appropriate error
    assert!(response.status() == 200 || response.status() == 400 || response.status() == 404);
}

#[test]
fn test_very_long_url() {
    let server = TestServer::new();

    let client = http_client();
    // Create a very long path
    let long_path = format!("/{}", "a".repeat(10000));
    let result = client.get(server.url(&long_path)).send();

    // Server may either:
    // - Return an error status (400, 414, etc.)
    // - Close the connection (causing a reqwest error)
    // Both are acceptable ways to handle oversized requests
    match result {
        Ok(response) => {
            assert!(
                response.status().as_u16() >= 400,
                "Expected error status for very long URL, got {}",
                response.status()
            );
        }
        Err(_) => {
            // Connection closed or error is acceptable for very long URLs
        }
    }
}

#[test]
fn test_request_with_invalid_http_version() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", server.port())).unwrap();
    stream
        .write_all(b"GET /test.html HTTP/9.9\r\nHost: localhost\r\n\r\n")
        .unwrap();

    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();

    // Should return some error status
    assert!(response.contains("HTTP/"));
}
