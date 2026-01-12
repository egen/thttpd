# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

thttpd (tiny/turbo/throttling HTTP server) is a lightweight, high-performance HTTP/1.1 web server written in C. Version 2.26. Key feature: URL-traffic-based throttling capability.

## Build Commands

```bash
# Modern compilers need -Wno-implicit-int due to old C syntax in configure
rm -f config.cache && CFLAGS="-Wno-implicit-int" ./configure

make                 # Build thttpd binary and subdirectories
make install         # Install binaries and man pages
make clean           # Remove object files and binaries
make distclean       # Remove everything including generated Makefile
```

To enable strict compiler warnings during development, create a `.devel` file in the root directory.

## Architecture

**Core Design:** Event-driven, single-threaded, non-forking HTTP server.

### Key Source Files

| File | Purpose |
|------|---------|
| `thttpd.c` | Main event loop, connection management, signal handling, CGI spawning |
| `libhttpd.c/h` | HTTP protocol implementation (request parsing, response generation, virtual hosting, auth) |
| `fdwatch.c/h` | Abstraction layer for select()/poll()/kqueue() - auto-selects best available |
| `mmc.c/h` | Memory-mapped file cache for efficient file serving |
| `timers.c/h` | Timer event scheduling (connection timeouts, cleanup, stats) |
| `match.c/h` | Shell-style wildcard pattern matching (`?`, `*`, `**`, `|`) |
| `tdate_parse.c/h` | HTTP date header parsing |
| `config.h` | Compile-time configuration options |

### Connection State Machine

Connections flow through states: ACCEPT → READ → SEND → LINGER. All tracked in `connecttab[]` array in thttpd.c.

### Signal Handlers (thttpd.c)

- SIGTERM/SIGINT: Graceful shutdown
- SIGCHLD: Reap CGI child processes
- SIGHUP: Re-open log file
- SIGUSR1: Graceful exit after connections drain
- SIGUSR2: Generate stats logs immediately

### Subdirectories

- `cgi-src/` - CGI helper programs (redirect, ssi, phf)
- `extras/` - Utility programs (htpasswd, makeweb)
- `scripts/` - Startup and wrapper scripts
- `contrib/redhat-rpm/` - RPM packaging files

## Key Data Structures (libhttpd.h)

- `httpd_server` - Server configuration (hostname, port, CGI pattern, limits)
- `httpd_conn` - Client connection state (buffers, parsed request data)
- `httpd_sockaddr` - Multi-family socket address (IPv4/IPv6)

## Build System Notes

- Uses autoconf (configure.in, Makefile.in templates)
- MIME type/encoding headers generated at build from .txt files
- Platform-specific optimizations auto-detected (select/poll/kqueue, IPv6, crypt libs)

## Integration Tests

Black-box integration tests in Rust, located in `tests/integration/`. These test the server's HTTP behavior without depending on implementation details.

### Running Tests

```bash
# Build thttpd first (from project root)
make

# Run tests
cd tests/integration
cargo test

# Verbose output
cargo test -- --nocapture
```

### Test Coverage (86 tests)

| File | Tests | Coverage |
|------|-------|----------|
| `http_basic.rs` | 10 | GET/HEAD, static files, query strings |
| `http_status.rs` | 13 | Status codes (200, 400, 404, 501), HTTP versions |
| `http_headers.rs` | 16 | Content-Type, MIME types, Last-Modified |
| `http_conditional.rs` | 12 | If-Modified-Since (304), Range requests (206) |
| `directory.rs` | 14 | Redirects, index files, directory listings |
| `security.rs` | 17 | Authentication, permissions, path traversal |

### Test Harness

- `TestServer` - Starts/stops thttpd with isolated temp directories and unique ports
- `create_file()`, `create_directory()`, `create_auth_file()` - Fixture helpers
- Tests run in parallel (each server instance gets its own port)

See `tests/integration/README.md` for detailed documentation and behavioral notes.
