# GE HealthCare MUSE Web App — Tasks

## Task 1: Project Scaffolding
- [ ] Update Cargo.toml with dependencies (loco-rs no-db, ge-healthcare-muse, serde, tokio, axum)
- [ ] Create config/development.yaml (port 5150, static assets, no DB)
- [ ] Create config/test.yaml
- [ ] Create src/bin/main.rs (Loco CLI entrypoint)
- [ ] Create src/lib.rs (module declarations)
- [ ] Create src/app.rs (App trait: routes, view engine initializer, no DB)
- [ ] Create src/initializers/mod.rs + view_engine.rs (Tera ViewEngine)
- [ ] Create stub modules: controllers/mod.rs, views/mod.rs, muse/mod.rs
- [ ] Create stub files: controllers/home.rs, controllers/upload.rs, views/home.rs, views/upload.rs, muse/svg.rs
- [ ] Verify: `cargo build` compiles
- [ ] Commit

## Task 2: Base Template + Homepage
- [ ] Create assets/static/style.css (layout, ECG grid, upload form, error alert styles)
- [ ] Create assets/views/base.html (HTMX 2.0.8 + Alpine.js 3.14.8 CDN, hx-boost)
- [ ] Create assets/views/home/index.html (MUSE intro, upload form with hx-post, Alpine filename preview)
- [ ] Update src/views/home.rs (Tera render context)
- [ ] Update src/controllers/home.rs (GET / with ViewEngine extractor)
- [ ] Verify: `cargo build` compiles
- [ ] Commit

## Task 3: Mock MUSE XML Fixture
- [ ] Create fixtures/sample_muse.xml (John Doe, 55yo, MALE, 72bpm, normal sinus rhythm, 12-lead)
- [ ] Verify: valid XML
- [ ] Commit

## Task 4: SVG Waveform Generation Module
- [ ] Write failing tests in tests/muse/svg_test.rs (SVG element, lead label, polyline, grid lines, 12-lead grid)
- [ ] Add [[test]] entry to Cargo.toml
- [ ] Run tests — verify they fail
- [ ] Implement src/muse/svg.rs (generate_lead_svg, generate_ecg_grid_html)
- [ ] Run tests — verify they pass
- [ ] Commit

## Task 5: MUSE Orchestration Module
- [ ] Implement src/muse/mod.rs (parse_and_build_context: XML parse, waveform decode, SVG gen, template context)
- [ ] Verify: `cargo build` compiles
- [ ] Commit

## Task 6: Upload Controller + Result/Error Templates
- [ ] Create assets/views/upload/error.html (styled alert partial)
- [ ] Create assets/views/upload/results.html (demographics, test info, measurements, diagnosis, ECG grid)
- [ ] Implement src/views/upload.rs (results + error view functions)
- [ ] Implement src/controllers/upload.rs (multipart upload, validation chain, parse, render)
- [ ] Verify: `cargo build` compiles
- [ ] Commit

## Task 7: Integration Tests
- [ ] Create tests/requests/upload_test.rs (valid upload, empty file, invalid XML)
- [ ] Add [[test]] entry to Cargo.toml
- [ ] Run tests — verify they pass
- [ ] Run full test suite: `cargo test`
- [ ] Run clippy: `cargo clippy`
- [ ] Commit

## Task 8: Final Verification
- [ ] Run full test suite: `cargo test`
- [ ] Run clippy: `cargo clippy`
- [ ] Build release: `cargo build --release`
- [ ] Smoke test: `cargo loco start` → visit localhost:5150, upload fixture
- [ ] Commit any final fixes
