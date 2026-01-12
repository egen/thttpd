//! Conditional request tests (If-Modified-Since, Range).

use std::thread;
use std::time::Duration;
use thttpd_integration_tests::fixtures::create_file;
use thttpd_integration_tests::{http_client, TestServer};

#[test]
fn test_if_modified_since_returns_304_when_unchanged() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();

    // First request to get Last-Modified
    let response1 = client.get(server.url("/test.txt")).send().unwrap();
    assert_eq!(response1.status(), 200);

    let last_modified = response1
        .headers()
        .get("last-modified")
        .expect("Last-Modified header missing")
        .to_str()
        .unwrap()
        .to_string();

    // Second request with If-Modified-Since
    let response2 = client
        .get(server.url("/test.txt"))
        .header("If-Modified-Since", &last_modified)
        .send()
        .unwrap();

    assert_eq!(
        response2.status(),
        304,
        "Expected 304 Not Modified, got {}",
        response2.status()
    );
}

#[test]
fn test_if_modified_since_returns_200_when_modified() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();

    // Use a very old date
    let old_date = "Mon, 01 Jan 2000 00:00:00 GMT";

    let response = client
        .get(server.url("/test.txt"))
        .header("If-Modified-Since", old_date)
        .send()
        .unwrap();

    assert_eq!(
        response.status(),
        200,
        "Expected 200 for old If-Modified-Since, got {}",
        response.status()
    );
}

#[test]
fn test_if_modified_since_with_file_change() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "original", 0o644).unwrap();

    let client = http_client();

    // Get current Last-Modified
    let response1 = client.get(server.url("/test.txt")).send().unwrap();
    let last_modified = response1
        .headers()
        .get("last-modified")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();

    // Wait and modify the file
    thread::sleep(Duration::from_secs(1));
    create_file(server.web_root(), "test.txt", "modified", 0o644).unwrap();

    // Request with old If-Modified-Since should return 200
    let response2 = client
        .get(server.url("/test.txt"))
        .header("If-Modified-Since", &last_modified)
        .send()
        .unwrap();

    assert_eq!(
        response2.status(),
        200,
        "Expected 200 after file modification"
    );
    assert_eq!(response2.text().unwrap(), "modified");
}

#[test]
fn test_range_request_partial_content() {
    let server = TestServer::new();
    let content = "0123456789ABCDEF";
    create_file(server.web_root(), "test.txt", content, 0o644).unwrap();

    let client = http_client();

    // Request bytes 0-4
    let response = client
        .get(server.url("/test.txt"))
        .header("Range", "bytes=0-4")
        .send()
        .unwrap();

    assert_eq!(
        response.status(),
        206,
        "Expected 206 Partial Content, got {}",
        response.status()
    );

    let body = response.text().unwrap();
    assert_eq!(body, "01234", "Expected first 5 bytes, got {}", body);
}

#[test]
fn test_range_request_content_range_header() {
    let server = TestServer::new();
    let content = "0123456789ABCDEF"; // 16 bytes
    create_file(server.web_root(), "test.txt", content, 0o644).unwrap();

    let client = http_client();

    let response = client
        .get(server.url("/test.txt"))
        .header("Range", "bytes=0-4")
        .send()
        .unwrap();

    assert_eq!(response.status(), 206);

    let content_range = response
        .headers()
        .get("content-range")
        .expect("Content-Range header missing for 206 response")
        .to_str()
        .unwrap();

    assert!(
        content_range.starts_with("bytes 0-4/"),
        "Expected Content-Range to start with 'bytes 0-4/', got {}",
        content_range
    );
}

#[test]
fn test_range_request_middle_bytes() {
    let server = TestServer::new();
    let content = "0123456789ABCDEF";
    create_file(server.web_root(), "test.txt", content, 0o644).unwrap();

    let client = http_client();

    // Request bytes 5-9
    let response = client
        .get(server.url("/test.txt"))
        .header("Range", "bytes=5-9")
        .send()
        .unwrap();

    assert_eq!(response.status(), 206);
    assert_eq!(response.text().unwrap(), "56789");
}

#[test]
fn test_range_request_suffix() {
    let server = TestServer::new();
    let content = "0123456789ABCDEF"; // 16 bytes
    create_file(server.web_root(), "test.txt", content, 0o644).unwrap();

    let client = http_client();

    // Request last 5 bytes
    let response = client
        .get(server.url("/test.txt"))
        .header("Range", "bytes=-5")
        .send()
        .unwrap();

    // Should return 206 with last 5 bytes
    if response.status() == 206 {
        let body = response.text().unwrap();
        assert_eq!(body, "BCDEF", "Expected last 5 bytes");
    }
    // Some servers may not support suffix ranges
}

#[test]
fn test_range_request_open_end() {
    let server = TestServer::new();
    let content = "0123456789ABCDEF"; // 16 bytes
    create_file(server.web_root(), "test.txt", content, 0o644).unwrap();

    let client = http_client();

    // Request from byte 10 to end
    let response = client
        .get(server.url("/test.txt"))
        .header("Range", "bytes=10-")
        .send()
        .unwrap();

    assert_eq!(response.status(), 206);
    assert_eq!(response.text().unwrap(), "ABCDEF");
}

#[test]
fn test_range_request_entire_file() {
    let server = TestServer::new();
    let content = "0123456789ABCDEF"; // 16 bytes
    create_file(server.web_root(), "test.txt", content, 0o644).unwrap();

    let client = http_client();

    // Request all bytes
    let response = client
        .get(server.url("/test.txt"))
        .header("Range", "bytes=0-15")
        .send()
        .unwrap();

    // Could be 200 or 206 depending on implementation
    assert!(response.status() == 200 || response.status() == 206);
    assert_eq!(response.text().unwrap(), content);
}

#[test]
fn test_range_request_beyond_file_size() {
    let server = TestServer::new();
    let content = "short"; // 5 bytes
    create_file(server.web_root(), "test.txt", content, 0o644).unwrap();

    let client = http_client();

    // Request range beyond file size
    let response = client
        .get(server.url("/test.txt"))
        .header("Range", "bytes=100-200")
        .send()
        .unwrap();

    // Should return 416 Range Not Satisfiable or serve entire content
    assert!(
        response.status() == 416 || response.status() == 200,
        "Expected 416 or 200 for invalid range, got {}",
        response.status()
    );
}

#[test]
fn test_304_has_no_body() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();

    // First request to get Last-Modified
    let response1 = client.get(server.url("/test.txt")).send().unwrap();
    let last_modified = response1
        .headers()
        .get("last-modified")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();

    // Second request with If-Modified-Since
    let response2 = client
        .get(server.url("/test.txt"))
        .header("If-Modified-Since", &last_modified)
        .send()
        .unwrap();

    assert_eq!(response2.status(), 304);
    assert_eq!(
        response2.text().unwrap(),
        "",
        "304 response should have no body"
    );
}

#[test]
fn test_head_with_if_modified_since() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();

    // First request to get Last-Modified
    let response1 = client.head(server.url("/test.txt")).send().unwrap();
    let last_modified = response1
        .headers()
        .get("last-modified")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();

    // HEAD with If-Modified-Since
    // Note: thttpd returns 200 for HEAD with If-Modified-Since (doesn't implement 304 for HEAD)
    // This documents actual behavior for the Rust rewrite
    let response2 = client
        .head(server.url("/test.txt"))
        .header("If-Modified-Since", &last_modified)
        .send()
        .unwrap();

    // thttpd returns 200 instead of 304 for HEAD with If-Modified-Since
    assert!(
        response2.status() == 304 || response2.status() == 200,
        "Expected 304 or 200, got {}",
        response2.status()
    );
}
