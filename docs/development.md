# Development Guide

## Prerequisites

- [Rust](https://rustup.rs/) (Edition 2024)
- No database required — the application is stateless

## Getting Started

```sh
# Clone the repository
git clone <repo-url>
cd ge-healthcare-muse-full-stack-with-rust-axum-loco-htmx-alpine

# Build the project
cargo build

# Run tests
cargo test

# Start the development server
cargo loco start
```

The server starts on `http://localhost:5150`.

## Commands

| Command | Description |
|---------|-------------|
| `cargo loco start` | Start development server (port 5150) |
| `cargo build` | Development build |
| `cargo build --release` | Optimized production build |
| `cargo test` | Run all tests |
| `cargo test --test muse` | Run SVG unit tests only |
| `cargo test --test requests` | Run integration tests only |
| `cargo clippy` | Lint checks |

## Project Layout

| Directory | Purpose |
|-----------|---------|
| `src/` | Rust source code (controllers, views, muse module) |
| `assets/views/` | Tera HTML templates |
| `assets/static/` | Static files (CSS) served at `/static` |
| `config/` | Loco environment configs (development, test) |
| `fixtures/` | Sample MUSE XML for testing |
| `tests/` | Unit and integration tests |
| `docs/` | Project documentation |

## Configuration

### Development (`config/development.yaml`)

- **Port:** 5150
- **Binding:** localhost
- **Static assets:** `assets/static/` → `/static`
- **Logging:** debug level, compact format, pretty backtraces

### Test (`config/test.yaml`)

- Same server settings as development
- Logging disabled
- Static asset `must_exist` set to false (tests don't require assets)

## Adding a New Page

1. Create a template in `assets/views/<section>/<page>.html`
2. Add a view function in `src/views/<section>.rs`
3. Add a controller handler in `src/controllers/<section>.rs` with route registration
4. Register the controller routes in `src/app.rs` → `fn routes()`
5. Add the module to `src/controllers/mod.rs` and `src/views/mod.rs`

## Template System

Templates use [Tera](https://keats.github.io/tera/) syntax (similar to Jinja2):

- `{% extends "base.html" %}` — Template inheritance
- `{% block content %}` — Block override
- `{{ variable }}` — Variable interpolation
- `{{ html_content | safe }}` — Raw HTML output (for SVGs)
- `{% for item in list %}` — Iteration
- `{% if condition %}` — Conditionals

Full-page templates extend `base.html`. HTMX partials (like `results.html` and `error.html`) are standalone HTML fragments.

## Frontend Libraries

Both HTMX and Alpine.js are loaded from CDN in `base.html`:

- **HTMX 2.0.8** — `cdn.jsdelivr.net/npm/htmx.org@2.0.8/dist/htmx.min.js`
- **Alpine.js 3.14.8** — `cdn.jsdelivr.net/npm/alpinejs@3.14.8/dist/cdn.min.js`

Both use the `defer` attribute to avoid blocking page render.

## Testing

### Unit Tests (`tests/muse/svg_test.rs`)

Test SVG generation functions:
- SVG element structure and attributes
- Lead label rendering
- Polyline waveform data
- Grid line generation
- 12-lead grid assembly

### Integration Tests (`tests/requests/upload_test.rs`)

Test the upload endpoint end-to-end using `axum-test`:
- Valid MUSE XML upload → verify demographics in response
- Empty file upload → verify error message
- Invalid XML upload → verify error message

Tests use `loco_rs::testing::prelude::request` to boot the full app context.
