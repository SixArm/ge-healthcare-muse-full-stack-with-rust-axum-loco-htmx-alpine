# Full-Stack with Rust Axum Loco HTMX Alpine.js

Server-rendered Rust web application using Loco framework with Tera templates, HTMX for dynamic page updates, and Alpine.js for client-side interactivity.

## Technology Stack

| Component | Version | Purpose |
|-----------|---------|---------|
| [Rust](https://rust-lang.org/) | Edition 2024 | Systems programming language |
| [axum](https://crates.io/crates/axum) | 0.8 | Web application framework |
| [Loco](https://loco.rs/) | 0.16 | Rails-like framework on axum |
| [Tera](https://keats.github.io/tera/) | 1.20 | Server-side template engine |
| [ge-healthcare-muse](https://crates.io/crates/ge-healthcare-muse) | 0.1 | MUSE XML parser and waveform decoder |
| [serde](https://serde.rs/) | 1.x | Serialization framework |
| [Assertables](https://crates.io/crates/assertables) | 9.8 | Assertion testing macros |
| [HTMX](https://htmx.org/) | 2.0.8 | AJAX navigation via hx-boost, multipart upload |
| [Alpine.js](https://alpinejs.dev/) | 3.14.8 | Client-side interactivity (filename preview, collapsible sections) |

## HTML Script Tags

```html
<script defer src="https://cdn.jsdelivr.net/npm/htmx.org@2.0.8/dist/htmx.min.js"></script>
<script defer src="https://cdn.jsdelivr.net/npm/alpinejs@3.14.8/dist/cdn.min.js"></script>
```

## Backend Pattern

- Loco framework with axum routing, no database
- Tera templates with `<body hx-boost="true">` for SPA-like navigation
- HTMX multipart POST for file upload with in-page partial replacement
- Server-side SVG waveform generation with ECG grid layout
- 4-step validation chain: non-empty → size limit → UTF-8 → XML parse

## Key Modules

| Module | Purpose |
|--------|---------|
| `src/controllers/upload.rs` | Multipart upload handler with validation chain |
| `src/muse/mod.rs` | XML parse orchestration + template context builder |
| `src/muse/svg.rs` | ECG SVG generation (individual leads + 12-lead grid) |
| `src/views/upload.rs` | Results and error template rendering |
| `src/initializers/view_engine.rs` | Tera ViewEngine initialization |

## Request Flow

```
POST /upload (multipart) → validate → parse XML → decode waveforms → generate SVGs → render template → HTMX partial
```

## Testing

- Unit tests: SVG generation (5 tests) using `assertables` macros
- Integration tests: Upload endpoint (3 tests) using `axum-test` + `loco_rs::testing`
- Test fixture: `fixtures/sample_muse.xml`

## Commands

```sh
cargo loco start              # Start development server (port 5150)
cargo build                   # Development build
cargo build --release         # Production build
cargo test                    # Run all tests (8 tests)
cargo clippy                  # Lint checks
```

## Configuration

Development server: port 5150, localhost binding, static assets at `/static`.

No database configuration needed — the application is stateless.
