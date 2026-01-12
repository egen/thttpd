//! Directory handling tests (redirects, index files, directory listing).

use thttpd_integration_tests::fixtures::{create_directory, create_file, TEST_HTML};
use thttpd_integration_tests::{http_client, TestServer};

#[test]
fn test_directory_redirect_adds_trailing_slash() {
    let server = TestServer::new();
    create_directory(server.web_root(), "subdir", 0o755).unwrap();
    create_file(server.web_root(), "subdir/index.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();

    // Request without trailing slash
    let response = client.get(server.url("/subdir")).send().unwrap();

    assert_eq!(
        response.status(),
        302,
        "Expected 302 redirect, got {}",
        response.status()
    );

    let location = response
        .headers()
        .get("location")
        .expect("Location header missing")
        .to_str()
        .unwrap();

    assert!(
        location.ends_with("/subdir/"),
        "Expected redirect to /subdir/, got {}",
        location
    );
}

#[test]
fn test_directory_with_trailing_slash_serves_index() {
    let server = TestServer::new();
    create_directory(server.web_root(), "subdir", 0o755).unwrap();
    create_file(server.web_root(), "subdir/index.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/subdir/")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), TEST_HTML);
}

#[test]
fn test_directory_serves_index_html() {
    let server = TestServer::new();
    create_file(server.web_root(), "index.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), TEST_HTML);
}

#[test]
fn test_directory_serves_index_htm() {
    let server = TestServer::new();
    // index.htm should be served when index.html doesn't exist
    create_file(server.web_root(), "index.htm", TEST_HTML, 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), TEST_HTML);
}

#[test]
fn test_directory_index_html_takes_priority() {
    let server = TestServer::new();
    create_file(
        server.web_root(),
        "index.html",
        "<html>index.html</html>",
        0o644,
    )
    .unwrap();
    create_file(
        server.web_root(),
        "index.htm",
        "<html>index.htm</html>",
        0o644,
    )
    .unwrap();

    let client = http_client();

    let response = client.get(server.url("/")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert!(response.text().unwrap().contains("index.html"));
}

#[test]
fn test_directory_listing_when_no_index() {
    let server = TestServer::new();
    create_directory(server.web_root(), "listing", 0o755).unwrap();
    create_file(server.web_root(), "listing/file1.txt", "content1", 0o644).unwrap();
    create_file(server.web_root(), "listing/file2.txt", "content2", 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/listing/")).send().unwrap();

    assert_eq!(response.status(), 200);

    let body = response.text().unwrap();
    // Directory listing should contain file names
    assert!(
        body.contains("file1.txt"),
        "Listing should contain file1.txt"
    );
    assert!(
        body.contains("file2.txt"),
        "Listing should contain file2.txt"
    );
}

#[test]
fn test_directory_listing_is_html() {
    let server = TestServer::new();
    create_directory(server.web_root(), "listing", 0o755).unwrap();
    create_file(server.web_root(), "listing/test.txt", "content", 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/listing/")).send().unwrap();

    assert_eq!(response.status(), 200);

    let content_type = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();

    assert!(
        content_type.contains("text/html"),
        "Directory listing should be HTML, got {}",
        content_type
    );
}

#[test]
fn test_directory_listing_contains_links() {
    let server = TestServer::new();
    create_directory(server.web_root(), "links", 0o755).unwrap();
    create_file(server.web_root(), "links/test.txt", "content", 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/links/")).send().unwrap();
    let body = response.text().unwrap();

    // Should contain an anchor tag linking to the file
    assert!(
        body.contains("<a") && body.contains("test.txt"),
        "Listing should contain links to files"
    );
}

#[test]
fn test_directory_listing_contains_parent_link() {
    let server = TestServer::new();
    create_directory(server.web_root(), "parent", 0o755).unwrap();
    create_file(server.web_root(), "parent/test.txt", "content", 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/parent/")).send().unwrap();
    let body = response.text().unwrap();

    // Should contain a link to parent directory
    assert!(
        body.contains("..") || body.contains("Parent"),
        "Listing should contain parent directory link"
    );
}

#[test]
fn test_nested_directory_redirect() {
    let server = TestServer::new();
    create_directory(server.web_root(), "a/b/c", 0o755).unwrap();
    create_file(server.web_root(), "a/b/c/index.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/a/b/c")).send().unwrap();

    assert_eq!(response.status(), 302);
}

#[test]
fn test_root_directory_no_redirect() {
    let server = TestServer::new();
    create_file(server.web_root(), "index.html", TEST_HTML, 0o644).unwrap();

    let client = http_client();

    // Root with trailing slash should work directly
    let response = client.get(server.url("/")).send().unwrap();

    assert_eq!(response.status(), 200);
}

#[test]
fn test_directory_listing_shows_subdirectories() {
    let server = TestServer::new();
    create_directory(server.web_root(), "parent/child", 0o755).unwrap();
    create_file(server.web_root(), "parent/file.txt", "content", 0o644).unwrap();

    let client = http_client();

    let response = client.get(server.url("/parent/")).send().unwrap();
    let body = response.text().unwrap();

    // Should show both the file and subdirectory
    assert!(body.contains("file.txt"), "Should list file");
    assert!(body.contains("child"), "Should list subdirectory");
}

#[test]
fn test_empty_directory_listing() {
    let server = TestServer::new();
    create_directory(server.web_root(), "empty", 0o755).unwrap();

    let client = http_client();

    let response = client.get(server.url("/empty/")).send().unwrap();

    assert_eq!(response.status(), 200);
    // Should still return valid HTML even for empty directory
    let body = response.text().unwrap();
    assert!(body.contains("<html") || body.contains("<HTML"));
}

#[test]
fn test_directory_with_special_characters() {
    let server = TestServer::new();
    create_directory(server.web_root(), "special", 0o755).unwrap();
    // File with HTML-special characters in name
    create_file(
        server.web_root(),
        "special/file<test>.txt",
        "content",
        0o644,
    )
    .unwrap_or_else(|_| {
        // Some filesystems don't allow < and > in filenames
        create_file(server.web_root(), "special/file_test.txt", "content", 0o644).unwrap();
    });

    let client = http_client();

    let response = client.get(server.url("/special/")).send().unwrap();

    // Should return 200 and properly escape special characters
    assert_eq!(response.status(), 200);
}
