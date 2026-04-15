# GE HealthCare MUSE + Full Stack with Rust Axum Loco HTMX Alpine

A server-rendered web application for uploading, parsing, and displaying GE HealthCare MUSE ECG XML files with 12-lead SVG waveform rendering.

## User Story

1. Visit the homepage
2. Read the introduction about GE HealthCare MUSE
3. Click "Upload a file" and select a MUSE XML file
4. View parsed results: demographics, measurements, diagnosis, 12-lead ECG waveforms

## Results Display

- Patient demographics (name, ID, age, gender)
- Test metadata (acquisition date/time, device, site)
- ECG measurements (ventricular/atrial rate, PR interval, QRS duration, QT/QTc, P/R/T axis)
- Diagnosis statements (e.g., "Normal sinus rhythm")
- 12-lead ECG waveforms (server-generated SVG in standard 4x3 grid + Lead II rhythm strip)

## Validation Chain

1. File is present in upload
2. File is non-empty
3. File is under 10 MB
4. File is valid UTF-8
5. File parses as valid MUSE XML

## Architecture

- **Framework:** Loco 0.16 (on axum 0.8), no database
- **Templates:** Tera server-side rendering with `hx-boost` for SPA-like navigation
- **Upload:** HTMX multipart POST with in-page partial replacement
- **Waveforms:** Server-side SVG generation with ECG grid lines and standard scaling
- **Interactivity:** Alpine.js for filename preview and collapsible sections

## Dependencies

- [ge-healthcare-muse](https://crates.io/crates/ge-healthcare-muse) — MUSE XML parser and waveform decoder
- [loco-rs](https://crates.io/crates/loco-rs) — Web framework
- [assertables](https://crates.io/crates/assertables) — Test assertion macros

## Project Structure

```
src/
├── app.rs                    # Loco App trait (routes, initializers)
├── controllers/
│   ├── home.rs               # GET / — homepage
│   └── upload.rs             # POST /upload — file upload + validation
├── muse/
│   ├── mod.rs                # XML parse + template context builder
│   └── svg.rs                # SVG waveform generation
├── views/
│   ├── home.rs               # Homepage view
│   └── upload.rs             # Results + error views
└── initializers/
    └── view_engine.rs        # Tera ViewEngine setup

assets/views/
├── base.html                 # Layout (HTMX + Alpine CDN)
├── home/index.html           # Homepage with upload form
└── upload/
    ├── results.html          # Parsed ECG results
    └── error.html            # Error alert partial

tests/
├── muse/svg_test.rs          # SVG generation unit tests (5 tests)
└── requests/upload_test.rs   # Upload endpoint integration tests (3 tests)
```

## Commands

```sh
cargo loco start              # Start development server (port 5150)
cargo build                   # Development build
cargo build --release         # Production build
cargo test                    # Run all tests (8 tests)
cargo clippy                  # Lint checks
```

## Documentation

- [README.md](README.md) — Project overview and quick start
- [docs/architecture.md](docs/architecture.md) — System architecture and data flow
- [docs/api.md](docs/api.md) — API endpoint reference
- [docs/development.md](docs/development.md) — Development guide
- [docs/testing.md](docs/testing.md) — Testing guide
- [docs/muse-format.md](docs/muse-format.md) — MUSE XML format reference
- [docs/deployment.md](docs/deployment.md) — Production deployment and containerization

## Deployment

- Podman/Docker container with multi-stage build
- Deploy to Civo Kubernetes cluster
- Stateless — no database or persistent storage required
