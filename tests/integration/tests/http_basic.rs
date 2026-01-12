//! Basic HTTP tests for GET and HEAD methods.

use thttpd_integration_tests::fixtures::{create_file, TEST_HTML, TEST_TEXT};
use thttpd_integration_tests::{http_client, TestServer};

#[test]
fn test_get_static_html_file() {
    let server = TestServer::new();
    create_file(server.web_root(), "index.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/index.html")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), TEST_HTML);
}

#[test]
fn test_get_static_text_file() {
    let server = TestServer::new();
    create_file(server.web_root(), "hello.txt", TEST_TEXT, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/hello.txt")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), TEST_TEXT);
}

#[test]
fn test_head_static_file() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.head(server.url("/test.html")).send().unwrap();

    assert_eq!(response.status(), 200);
    // Content-Length should still be set
    assert!(response.headers().contains_key("content-length"));
    // HEAD should return headers but no body
    assert_eq!(response.text().unwrap(), "");
}

#[test]
fn test_get_file_in_subdirectory() {
    let server = TestServer::new();
    create_file(server.web_root(), "subdir/page.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/subdir/page.html")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), TEST_HTML);
}

#[test]
fn test_get_deeply_nested_file() {
    let server = TestServer::new();
    create_file(server.web_root(), "a/b/c/deep.txt", "Deep content", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/a/b/c/deep.txt")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), "Deep content");
}

#[test]
fn test_get_file_with_spaces_encoded() {
    let server = TestServer::new();
    create_file(server.web_root(), "my file.txt", "spaced content", 0o644).unwrap();

    let client = http_client();
    // URL-encoded space
    let response = client.get(server.url("/my%20file.txt")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), "spaced content");
}

#[test]
fn test_get_large_file() {
    let server = TestServer::new();
    // Create a 100KB file
    let content = "X".repeat(100 * 1024);
    create_file(server.web_root(), "large.bin", &content, 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/large.bin")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.bytes().unwrap().len(), 100 * 1024);
}

#[test]
fn test_get_empty_file() {
    let server = TestServer::new();
    create_file(server.web_root(), "empty.txt", "", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/empty.txt")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), "");
}

#[test]
fn test_get_binary_content() {
    let server = TestServer::new();
    // Write binary content directly
    let path = server.web_root().join("binary.bin");
    let binary_data: Vec<u8> = (0..=255).collect();
    std::fs::write(&path, &binary_data).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }

    let client = http_client();
    let response = client.get(server.url("/binary.bin")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.bytes().unwrap().as_ref(), binary_data.as_slice());
}

#[test]
fn test_get_with_query_string() {
    let server = TestServer::new();
    create_file(server.web_root(), "page.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();
    // Query strings should be ignored for static files
    let response = client
        .get(server.url("/page.html?foo=bar&baz=qux"))
        .send()
        .unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), TEST_HTML);
}
