//! HTTP response header tests.

use thttpd_integration_tests::fixtures::{create_file, TEST_CSS, TEST_HTML};
use thttpd_integration_tests::{http_client, TestServer};

#[test]
fn test_content_type_html() {
    let server = TestServer::new();
    create_file(server.web_root(), "page.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/page.html")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .expect("Content-Type header missing")
        .to_str()
        .unwrap();

    assert!(
        content_type.starts_with("text/html"),
        "Expected text/html, got {}",
        content_type
    );
}

#[test]
fn test_content_type_htm() {
    let server = TestServer::new();
    create_file(server.web_root(), "page.htm", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/page.htm")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(content_type.starts_with("text/html"));
}

#[test]
fn test_content_type_css() {
    let server = TestServer::new();
    create_file(server.web_root(), "style.css", TEST_CSS, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/style.css")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(
        content_type.starts_with("text/css"),
        "Expected text/css, got {}",
        content_type
    );
}

#[test]
fn test_content_type_plain_text() {
    let server = TestServer::new();
    create_file(server.web_root(), "readme.txt", "plain text", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/readme.txt")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(
        content_type.starts_with("text/plain"),
        "Expected text/plain, got {}",
        content_type
    );
}

#[test]
fn test_content_type_jpeg() {
    let server = TestServer::new();
    // Create a minimal JPEG (not valid image data, but enough to test MIME type)
    create_file(server.web_root(), "image.jpg", "fake jpeg", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/image.jpg")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(
        content_type.contains("image/jpeg"),
        "Expected image/jpeg, got {}",
        content_type
    );
}

#[test]
fn test_content_type_png() {
    let server = TestServer::new();
    create_file(server.web_root(), "image.png", "fake png", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/image.png")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(
        content_type.contains("image/png"),
        "Expected image/png, got {}",
        content_type
    );
}

#[test]
fn test_content_type_gif() {
    let server = TestServer::new();
    create_file(server.web_root(), "image.gif", "fake gif", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/image.gif")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(
        content_type.contains("image/gif"),
        "Expected image/gif, got {}",
        content_type
    );
}

#[test]
fn test_content_type_pdf() {
    let server = TestServer::new();
    create_file(server.web_root(), "doc.pdf", "fake pdf", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/doc.pdf")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(
        content_type.contains("application/pdf"),
        "Expected application/pdf, got {}",
        content_type
    );
}

#[test]
fn test_content_type_unknown_extension() {
    let server = TestServer::new();
    // Unknown extension should default to text/plain (per mime_types.txt comment)
    create_file(server.web_root(), "file.xyz123", "unknown type", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/file.xyz123")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    // Should default to text/plain for unknown extensions
    assert!(
        content_type.starts_with("text/plain") || content_type.contains("octet-stream"),
        "Expected text/plain or octet-stream for unknown extension, got {}",
        content_type
    );
}

#[test]
fn test_content_length_header() {
    let server = TestServer::new();
    let content = "Hello, World!";
    create_file(server.web_root(), "test.txt", content, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/test.txt")).send().unwrap();

    let content_length: usize = response
        .headers()
        .get("content-length")
        .expect("Content-Length header missing")
        .to_str()
        .unwrap()
        .parse()
        .unwrap();

    assert_eq!(content_length, content.len());
}

#[test]
fn test_last_modified_header_present() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/test.txt")).send().unwrap();

    assert!(
        response.headers().contains_key("last-modified"),
        "Last-Modified header missing"
    );
}

#[test]
fn test_last_modified_header_format() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/test.txt")).send().unwrap();

    let last_modified = response
        .headers()
        .get("last-modified")
        .unwrap()
        .to_str()
        .unwrap();

    // HTTP date format should contain day name and GMT
    assert!(
        last_modified.contains("GMT"),
        "Last-Modified should be in HTTP date format with GMT, got {}",
        last_modified
    );
}

#[test]
fn test_server_header_present() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/test.txt")).send().unwrap();

    let server_header = response.headers().get("server");
    assert!(server_header.is_some(), "Server header missing");

    let server_value = server_header.unwrap().to_str().unwrap();
    assert!(
        server_value.contains("thttpd"),
        "Server header should identify thttpd, got {}",
        server_value
    );
}

#[test]
fn test_date_header_present() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/test.txt")).send().unwrap();

    assert!(
        response.headers().contains_key("date"),
        "Date header missing"
    );
}

#[test]
fn test_content_type_includes_charset() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/test.html")).send().unwrap();

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    // Text types should include charset
    assert!(
        content_type.contains("charset="),
        "Content-Type for HTML should include charset, got {}",
        content_type
    );
}

#[test]
fn test_head_returns_same_headers_as_get() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let get_response = client.get(server.url("/test.html")).send().unwrap();
    let head_response = client.head(server.url("/test.html")).send().unwrap();

    // Key headers should match
    assert_eq!(
        get_response.headers().get("content-type"),
        head_response.headers().get("content-type")
    );
    assert_eq!(
        get_response.headers().get("content-length"),
        head_response.headers().get("content-length")
    );
    assert_eq!(
        get_response.headers().get("last-modified"),
        head_response.headers().get("last-modified")
    );
}
