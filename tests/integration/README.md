# thttpd Integration Tests

Black-box integration tests for thttpd, designed to serve as a behavioral specification for a Rust rewrite.

## Prerequisites

Build thttpd first (from the project root):

```bash
rm -f config.cache
CFLAGS="-Wno-implicit-int" ./configure
make
```

## Running Tests

```bash
cd tests/integration
cargo test
```

For verbose output:

```bash
cargo test -- --nocapture
```

## Test Structure

| File | Tests | Coverage |
|------|-------|----------|
| `http_basic.rs` | 10 | GET/HEAD methods, static files, query strings, binary content |
| `http_status.rs` | 13 | Status codes (200, 400, 404, 501), HTTP/1.0 vs 1.1 |
| `http_headers.rs` | 16 | Content-Type, MIME types, Content-Length, Last-Modified |
| `http_conditional.rs` | 12 | If-Modified-Since (304), Range requests (206) |
| `directory.rs` | 14 | Directory redirects, index files, directory listings |
| `security.rs` | 17 | Authentication, permissions, path traversal prevention |

**Total: 86 tests**

## Test Harness

The test harness (`src/lib.rs`) provides:

- `TestServer` - Starts/stops thttpd instances with isolated temp directories
- Automatic port allocation for parallel test execution
- `http_client()` - Pre-configured reqwest client (no redirect following, 10s timeout)

### Fixtures (`src/fixtures.rs`)

- `create_file(dir, name, content, mode)` - Create files with specific permissions
- `create_directory(dir, name, mode)` - Create directories
- `create_auth_file(dir, users)` - Create .htpasswd files using the htpasswd binary

## Behavioral Notes for Rust Rewrite

The tests document several thttpd behaviors that may inform the Rust implementation:

### HTTP Method Handling

- **POST to static files**: Returns 200 (serves the file) rather than 501 Not Implemented
- **PUT/DELETE**: Returns 501 Not Implemented

### Conditional Requests

- **GET with If-Modified-Since**: Returns 304 Not Modified when file unchanged
- **HEAD with If-Modified-Since**: Returns 200 (not 304) - thttpd doesn't implement conditional HEAD

### Range Requests

- Supports `bytes=start-end`, `bytes=start-`, and `bytes=-suffix` formats
- Returns 206 Partial Content with Content-Range header
- Invalid ranges beyond file size return 416 or 200

### Directory Handling

- Requests to `/dir` redirect to `/dir/` (302 Found)
- Index file priority: index.html > index.htm > index.xhtml > index.cgi
- Auto-generates HTML directory listings when no index file exists

### Authentication

- Uses .htpasswd files with DES crypt password hashes
- Returns 401 Unauthorized with WWW-Authenticate: Basic header
- Direct access to .htpasswd file returns 403 Forbidden (after auth)

### Security

- Path traversal (`..`) is blocked and normalized
- URL-encoded `%2e%2e` traversal is blocked
- Non-world-readable files (mode 000) return 403
- Symlinks: Behavior depends on `-nos` flag (no symlink check)

### Edge Cases

- **Very long URLs**: Server closes connection (no HTTP response)
- **Very long headers**: Server closes connection
- **HTTP/1.1 without Host header**: Returns 400 Bad Request
- **HTTP/1.0 without Host header**: Works (Host not required)

## Adding New Tests

1. Create test functions in the appropriate file (or create a new file in `tests/`)
2. Use `TestServer::new()` to start a server
3. Use fixture functions to create test files
4. Use `http_client()` for HTTP requests
5. Server automatically stops when `TestServer` is dropped

Example:

```rust
#[test]
fn test_example() {
    let server = TestServer::new();
    create_file(server.web_root(), "test.txt", "content", 0o644).unwrap();

    let client = http_client();
    let response = client.get(server.url("/test.txt")).send().unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.text().unwrap(), "content");
}
```
