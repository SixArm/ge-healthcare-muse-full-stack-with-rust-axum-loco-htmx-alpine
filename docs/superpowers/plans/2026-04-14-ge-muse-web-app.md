# GE HealthCare MUSE Web App Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a server-rendered web app that uploads, parses, and displays GE HealthCare MUSE ECG XML files with 12-lead SVG waveform rendering.

**Architecture:** Loco 0.16 framework (no database) with Tera templates. File upload via HTMX multipart POST, parsing via `ge-healthcare-muse` crate, server-side SVG waveform generation. Alpine.js for client-side interactivity.

**Tech Stack:** Rust (Edition 2024), Loco 0.16, axum 0.8, Tera, ge-healthcare-muse, HTMX 2.0.8, Alpine.js 3.14.8, Assertables 9.8

---

## File Map

```
Cargo.toml                              # Dependencies (loco-rs no-db, ge-healthcare-muse, etc.)
config/development.yaml                 # Loco config: port 5150, static assets, no DB
config/test.yaml                        # Loco config for test environment
src/bin/main.rs                         # Loco CLI entrypoint
src/lib.rs                              # Module declarations
src/app.rs                              # App trait: routes, initializers, no DB
src/initializers/mod.rs                 # Initializer module
src/initializers/view_engine.rs         # Tera ViewEngine initializer
src/controllers/mod.rs                  # Controller module
src/controllers/home.rs                 # GET / — homepage
src/controllers/upload.rs               # POST /upload — file upload + parse
src/views/mod.rs                        # View module
src/views/home.rs                       # Homepage template context
src/views/upload.rs                     # Results + error template context
src/muse/mod.rs                         # MUSE orchestration: parse, decode, build context
src/muse/svg.rs                         # SVG generation from waveform samples
assets/views/base.html                  # Base layout: HTMX + Alpine.js CDN, hx-boost
assets/views/home/index.html            # Homepage: intro + upload form
assets/views/upload/results.html        # Results partial: demographics, measurements, SVGs
assets/views/upload/error.html          # Error partial: styled alert
assets/static/style.css                 # Minimal CSS for ECG grid + layout
fixtures/sample_muse.xml                # Mock MUSE XML (generated)
tests/muse/mod.rs                       # Test module
tests/muse/svg_test.rs                  # SVG generation unit tests
tests/requests/mod.rs                   # Test module
tests/requests/upload_test.rs           # Upload endpoint integration tests
```

---

### Task 1: Project Scaffolding

**Files:**
- Modify: `Cargo.toml`
- Create: `config/development.yaml`
- Create: `config/test.yaml`
- Create: `src/bin/main.rs`
- Create: `src/lib.rs`
- Create: `src/app.rs`
- Create: `src/initializers/mod.rs`
- Create: `src/initializers/view_engine.rs`
- Create: `src/controllers/mod.rs`
- Create: `src/views/mod.rs`
- Create: `src/muse/mod.rs`

- [ ] **Step 1: Update Cargo.toml**

```toml
[package]
name = "ge-healthcare-muse-full-stack-with-rust-axum-loco-htmx-alpine"
version = "0.1.0"
edition = "2024"
default-run = "ge-healthcare-muse-cli"

[dependencies]
loco-rs = { version = "0.16", default-features = false, features = ["cli"] }
ge-healthcare-muse = "0.1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", default-features = false, features = ["rt-multi-thread"] }
async-trait = "0.1"
axum = "0.8"
tracing = "0.1"

[dev-dependencies]
loco-rs = { version = "0.16", default-features = false, features = ["cli", "testing"] }
assertables = "9.8"
serial_test = "3"
insta = { version = "1", features = ["redactions", "yaml", "filters"] }

[[bin]]
name = "ge-healthcare-muse-cli"
path = "src/bin/main.rs"
```

- [ ] **Step 2: Create config/development.yaml**

```yaml
logger:
  enable: true
  pretty_backtrace: true
  level: debug
  format: compact

server:
  port: 5150
  binding: localhost
  host: http://localhost
  middlewares:
    static:
      enable: true
      must_exist: true
      precompressed: false
      folder:
        uri: "/static"
        path: "assets/static"
```

- [ ] **Step 3: Create config/test.yaml**

```yaml
logger:
  enable: false
  level: warn
  format: compact

server:
  port: 5150
  binding: localhost
  host: http://localhost
  middlewares:
    static:
      enable: true
      must_exist: true
      precompressed: false
      folder:
        uri: "/static"
        path: "assets/static"
```

- [ ] **Step 4: Create src/bin/main.rs**

```rust
use ge_healthcare_muse_full_stack_with_rust_axum_loco_htmx_alpine::app::App;
use loco_rs::cli;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    cli::main::<App>().await
}
```

- [ ] **Step 5: Create src/lib.rs**

```rust
pub mod app;
pub mod controllers;
pub mod initializers;
pub mod muse;
pub mod views;
```

- [ ] **Step 6: Create src/app.rs**

```rust
use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::Queue,
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    environment::Environment,
    task::Tasks,
    Result,
};

use crate::controllers;
use crate::initializers;

pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self>(mode, environment, config).await
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![
            Box::new(initializers::view_engine::ViewEngineInitializer),
        ])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes()
            .add_route(controllers::home::routes())
            .add_route(controllers::upload::routes())
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    fn register_tasks(_tasks: &mut Tasks) {}
}
```

- [ ] **Step 7: Create src/initializers/mod.rs**

```rust
pub mod view_engine;
```

- [ ] **Step 8: Create src/initializers/view_engine.rs**

```rust
use async_trait::async_trait;
use axum::{Extension, Router as AxumRouter};
use loco_rs::{
    app::{AppContext, Initializer},
    controller::views::{engines, ViewEngine},
    Result,
};

pub struct ViewEngineInitializer;

#[async_trait]
impl Initializer for ViewEngineInitializer {
    fn name(&self) -> String {
        "view-engine".to_string()
    }

    async fn after_routes(&self, router: AxumRouter, _ctx: &AppContext) -> Result<AxumRouter> {
        let tera_engine = engines::TeraView::build()?;
        Ok(router.layer(Extension(ViewEngine::from(tera_engine))))
    }
}
```

- [ ] **Step 9: Create stub modules**

`src/controllers/mod.rs`:
```rust
pub mod home;
pub mod upload;
```

`src/views/mod.rs`:
```rust
pub mod home;
pub mod upload;
```

`src/muse/mod.rs`:
```rust
pub mod svg;
```

- [ ] **Step 10: Create stub files so the project compiles**

`src/controllers/home.rs`:
```rust
use loco_rs::prelude::*;

pub fn routes() -> Routes {
    Routes::new()
        .prefix("")
        .add("/", get(index))
}

async fn index() -> Result<Response> {
    format::html("<h1>GE HealthCare MUSE</h1>")
}
```

`src/controllers/upload.rs`:
```rust
use loco_rs::prelude::*;

pub fn routes() -> Routes {
    Routes::new()
        .prefix("upload")
        .add("/", post(handle_upload))
}

async fn handle_upload() -> Result<Response> {
    format::html("<p>Upload endpoint placeholder</p>")
}
```

`src/views/home.rs`:
```rust
// Homepage view — will be implemented in Task 3
```

`src/views/upload.rs`:
```rust
// Upload views — will be implemented in Task 5
```

`src/muse/svg.rs`:
```rust
// SVG generation — will be implemented in Task 4
```

- [ ] **Step 11: Verify the project compiles**

Run: `cargo build`
Expected: Compiles with no errors (warnings are OK at this stage).

- [ ] **Step 12: Commit**

```bash
git add Cargo.toml Cargo.lock config/ src/ assets/
git commit -m "feat: scaffold Loco project with controllers, views, initializers (no DB)"
```

---

### Task 2: Base Template + Homepage

**Files:**
- Create: `assets/views/base.html`
- Create: `assets/views/home/index.html`
- Create: `assets/static/style.css`
- Modify: `src/controllers/home.rs`
- Modify: `src/views/home.rs`

- [ ] **Step 1: Create assets/static/style.css**

```css
* { box-sizing: border-box; margin: 0; padding: 0; }

body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    line-height: 1.6;
    color: #333;
    max-width: 960px;
    margin: 0 auto;
    padding: 2rem;
}

h1 { margin-bottom: 1rem; color: #1a1a2e; }
h2 { margin: 1.5rem 0 0.5rem; color: #2d3436; }
h3 { margin: 1rem 0 0.5rem; color: #2d3436; }

.intro { margin-bottom: 2rem; }

.upload-form {
    border: 2px dashed #ccc;
    border-radius: 8px;
    padding: 2rem;
    text-align: center;
    margin-bottom: 2rem;
}

.upload-form input[type="file"] { margin: 1rem 0; }

.upload-form button {
    background: #0066cc;
    color: white;
    border: none;
    padding: 0.75rem 2rem;
    border-radius: 4px;
    cursor: pointer;
    font-size: 1rem;
}

.upload-form button:hover { background: #0052a3; }

.file-preview { color: #666; font-size: 0.9rem; margin-top: 0.5rem; }

.error-alert {
    background: #fee;
    border: 1px solid #fcc;
    border-radius: 4px;
    padding: 1rem;
    color: #c00;
    margin-bottom: 1rem;
}

.results-section { margin-bottom: 2rem; }

table {
    border-collapse: collapse;
    width: 100%;
    margin-bottom: 1rem;
}

th, td {
    border: 1px solid #ddd;
    padding: 0.5rem;
    text-align: left;
}

th { background: #f5f5f5; font-weight: 600; }

.ecg-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 0.5rem;
    margin-bottom: 1rem;
}

.ecg-lead { border: 1px solid #eee; padding: 0.25rem; }
.ecg-lead-label { font-size: 0.8rem; font-weight: 600; color: #666; }

.ecg-rhythm-strip { width: 100%; border: 1px solid #eee; padding: 0.25rem; }

.diagnosis-list { list-style: none; padding: 0; }
.diagnosis-list li { padding: 0.25rem 0; border-bottom: 1px solid #eee; }

.htmx-indicator { display: none; }
.htmx-request .htmx-indicator { display: inline; }
```

- [ ] **Step 2: Create assets/views/base.html**

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{% block title %}GE HealthCare MUSE{% endblock %}</title>
    <link rel="stylesheet" href="/static/style.css">
    <script defer src="https://cdn.jsdelivr.net/npm/htmx.org@2.0.8/dist/htmx.min.js"></script>
    <script defer src="https://cdn.jsdelivr.net/npm/alpinejs@3.14.8/dist/cdn.min.js"></script>
</head>
<body hx-boost="true">
    {% block content %}{% endblock %}
</body>
</html>
```

- [ ] **Step 3: Create assets/views/home/index.html**

```html
{% extends "base.html" %}

{% block title %}GE HealthCare MUSE — Upload ECG{% endblock %}

{% block content %}
<h1>GE HealthCare MUSE</h1>

<div class="intro">
    <p>
        GE HealthCare MUSE is a cardiology information system that manages ECG
        (electrocardiogram) data. MUSE stores, retrieves, and analyzes resting
        12-lead ECG recordings in XML format, capturing patient demographics,
        test information, diagnostic statements, measurements, and full
        waveform data for all 12 leads.
    </p>
</div>

<div class="upload-form" x-data="{ fileName: '' }">
    <h2>Upload a MUSE XML File</h2>
    <form hx-post="/upload" hx-target="#results" hx-encoding="multipart/form-data">
        <div>
            <input
                type="file"
                name="file"
                accept=".xml"
                @change="fileName = $event.target.files[0]?.name || ''"
            >
        </div>
        <div class="file-preview" x-show="fileName" x-text="'Selected: ' + fileName"></div>
        <div style="margin-top: 1rem;">
            <button type="submit">Upload a file</button>
            <span class="htmx-indicator">Uploading...</span>
        </div>
    </form>
</div>

<div id="results"></div>
{% endblock %}
```

- [ ] **Step 4: Update src/views/home.rs**

```rust
use loco_rs::prelude::*;

pub fn index(v: impl ViewRenderer) -> Result<impl IntoResponse> {
    format::render().view(&v, "home/index.html", data!({}))
}
```

- [ ] **Step 5: Update src/controllers/home.rs**

```rust
use loco_rs::{
    controller::views::{engines::TeraView, ViewEngine},
    prelude::*,
};

use crate::views;

pub fn routes() -> Routes {
    Routes::new()
        .prefix("")
        .add("/", get(index))
}

async fn index(ViewEngine(v): ViewEngine<TeraView>) -> Result<impl IntoResponse> {
    views::home::index(v)
}
```

- [ ] **Step 6: Verify the homepage renders**

Run: `cargo build`
Expected: Compiles successfully.

- [ ] **Step 7: Commit**

```bash
git add assets/ src/controllers/home.rs src/views/home.rs
git commit -m "feat: add base template, homepage with MUSE intro and upload form"
```

---

### Task 3: Mock MUSE XML Fixture

**Files:**
- Create: `fixtures/sample_muse.xml`

- [ ] **Step 1: Create fixtures/sample_muse.xml**

Generate a realistic mock MUSE XML file with fictional patient data. This file uses the standard GE MUSE XML structure that the `ge-healthcare-muse` crate can parse.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<RestingECG>
  <PatientDemographics>
    <PatientID>ECG-2026-001</PatientID>
    <PatientLastName>Doe</PatientLastName>
    <PatientFirstName>John</PatientFirstName>
    <PatientAge>55 Years</PatientAge>
    <DateofBirth>01-15-1971</DateofBirth>
    <Gender>MALE</Gender>
    <Race>UNSPECIFIED</Race>
  </PatientDemographics>
  <TestDemographics>
    <DataType>RESTING</DataType>
    <Site>1</Site>
    <SiteName>Cardiology Lab</SiteName>
    <AcquisitionDevice>MUSE-CART-001</AcquisitionDevice>
    <Status>CONFIRMED</Status>
    <AcquisitionDate>01-15-2026</AcquisitionDate>
    <AcquisitionTime>14:30:00</AcquisitionTime>
    <AcquisitionSoftwareVersion>1.0.0</AcquisitionSoftwareVersion>
  </TestDemographics>
  <Diagnosis>
    <DiagnosisStatement>
      <StmtFlag>ENDSLINE</StmtFlag>
      <StmtText>Normal sinus rhythm</StmtText>
    </DiagnosisStatement>
    <DiagnosisStatement>
      <StmtFlag>ENDSLINE</StmtFlag>
      <StmtText>Normal ECG</StmtText>
    </DiagnosisStatement>
  </Diagnosis>
  <RestingECGMeasurements>
    <VentricularRate>72</VentricularRate>
    <AtrialRate>72</AtrialRate>
    <PRInterval>162</PRInterval>
    <QRSDuration>88</QRSDuration>
    <QTInterval>394</QTInterval>
    <QTCorrected>412</QTCorrected>
    <PAxis>60</PAxis>
    <RAxis>45</RAxis>
    <TAxis>30</TAxis>
  </RestingECGMeasurements>
  <Waveform>
    <WaveformType>Rhythm</WaveformType>
    <NumberOfLeads>12</NumberOfLeads>
    <SampleType>SHORT</SampleType>
    <SampleBase>500</SampleBase>
  </Waveform>
</RestingECG>
```

Note: This fixture omits base64-encoded waveform data in the LeadData elements for now. The waveform SVG generation tests (Task 4) will use programmatic sample data. A full fixture with encoded waveform data can be generated later using the crate's `to_xml()` if needed for integration tests. The XML parse validation test only needs the structure to be valid.

- [ ] **Step 2: Verify the fixture parses with the crate**

Write a quick test in a temporary file or use `cargo test` (we'll write the real test in Task 6). For now, just verify the file exists and is valid XML.

Run: `xmllint --noout fixtures/sample_muse.xml 2>&1 || echo "xmllint not available, skipping"`
Expected: No errors, or xmllint not available.

- [ ] **Step 3: Commit**

```bash
git add fixtures/
git commit -m "feat: add mock MUSE XML fixture with patient demographics, measurements, diagnosis"
```

---

### Task 4: SVG Waveform Generation Module

**Files:**
- Modify: `src/muse/svg.rs`
- Create: `tests/muse/mod.rs`
- Create: `tests/muse/svg_test.rs`

- [ ] **Step 1: Write the failing SVG generation test**

Create `tests/muse/mod.rs`:
```rust
mod svg_test;
```

Create `tests/muse/svg_test.rs`:
```rust
use assertables::*;
use ge_healthcare_muse_full_stack_with_rust_axum_loco_htmx_alpine::muse::svg;

#[test]
fn test_generate_lead_svg_contains_svg_element() {
    let samples: Vec<i16> = (0..500).map(|i| ((i as f64 * 0.05).sin() * 200.0) as i16).collect();
    let result = svg::generate_lead_svg(&samples, 500, 5.0, "I");
    assert_starts_with!(result, "<svg");
    assert_contains!(result, "</svg>");
}

#[test]
fn test_generate_lead_svg_contains_lead_label() {
    let samples: Vec<i16> = vec![0; 100];
    let result = svg::generate_lead_svg(&samples, 500, 5.0, "V1");
    assert_contains!(result, "V1");
}

#[test]
fn test_generate_lead_svg_contains_polyline() {
    let samples: Vec<i16> = vec![0, 100, 200, 100, 0];
    let result = svg::generate_lead_svg(&samples, 500, 5.0, "II");
    assert_contains!(result, "<polyline");
}

#[test]
fn test_generate_lead_svg_has_grid_lines() {
    let samples: Vec<i16> = vec![0; 100];
    let result = svg::generate_lead_svg(&samples, 500, 5.0, "III");
    assert_contains!(result, "<line");
}

#[test]
fn test_generate_ecg_grid_html_contains_all_leads() {
    let lead_names = vec!["I", "II", "III", "aVR", "aVL", "aVF", "V1", "V2", "V3", "V4", "V5", "V6"];
    let lead_svgs: Vec<(String, String)> = lead_names
        .iter()
        .map(|name| {
            let samples: Vec<i16> = vec![0; 100];
            let svg_str = svg::generate_lead_svg(&samples, 500, 5.0, name);
            (name.to_string(), svg_str)
        })
        .collect();
    let grid_html = svg::generate_ecg_grid_html(&lead_svgs);
    for name in &lead_names {
        assert_contains!(grid_html, name);
    }
    assert_contains!(grid_html, "ecg-grid");
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test --test muse`
Expected: FAIL — `svg::generate_lead_svg` not found.

Note: For `tests/muse/` to work as an integration test, add to `Cargo.toml`:
```toml
[[test]]
name = "muse"
path = "tests/muse/mod.rs"
```

- [ ] **Step 3: Implement src/muse/svg.rs**

```rust
/// Generate an SVG string for a single ECG lead.
///
/// - `samples`: decoded i16 waveform samples
/// - `sample_rate`: samples per second (typically 500)
/// - `amplitude_units_per_bit`: microvolts per bit (typically 5.0)
/// - `lead_id`: label for the lead (e.g., "I", "V1")
///
/// Standard ECG paper: 25mm/s horizontal, 10mm/mV vertical.
pub fn generate_lead_svg(
    samples: &[i16],
    sample_rate: u32,
    amplitude_units_per_bit: f64,
    lead_id: &str,
) -> String {
    let width = 400.0_f64;
    let height = 150.0_f64;
    let padding = 10.0_f64;

    let draw_width = width - 2.0 * padding;
    let draw_height = height - 2.0 * padding;
    let center_y = height / 2.0;

    // Scale factors
    let x_scale = if samples.is_empty() {
        1.0
    } else {
        draw_width / samples.len() as f64
    };

    // Convert amplitude: samples are in ADC units, multiply by units_per_bit to get microvolts.
    // Standard ECG: 10mm per 1000µV (1mV). So pixels_per_uv = draw_height / (2 * max_uv_range).
    // Use a fixed range of ±1500µV for consistent display.
    let uv_range = 1500.0;
    let y_scale = (draw_height / 2.0) / uv_range;

    // Build polyline points
    let points: String = samples
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let x = padding + i as f64 * x_scale;
            let uv = s as f64 * amplitude_units_per_bit;
            let y = center_y - uv * y_scale;
            format!("{:.1},{:.1}", x, y)
        })
        .collect::<Vec<_>>()
        .join(" ");

    // Build grid lines (light background, major every ~5mm equivalent)
    let grid_spacing = 20.0;
    let mut grid_lines = String::new();

    // Vertical grid lines
    let mut x = padding;
    while x <= width - padding {
        grid_lines.push_str(&format!(
            r#"<line x1="{x:.1}" y1="{p}" x2="{x:.1}" y2="{h:.1}" stroke="#fcc" stroke-width="0.5"/>"#,
            x = x,
            p = padding,
            h = height - padding,
        ));
        x += grid_spacing;
    }

    // Horizontal grid lines
    let mut y = padding;
    while y <= height - padding {
        grid_lines.push_str(&format!(
            r#"<line x1="{p}" y1="{y:.1}" x2="{w:.1}" y2="{y:.1}" stroke="#fcc" stroke-width="0.5"/>"#,
            p = padding,
            y = y,
            w = width - padding,
        ));
        y += grid_spacing;
    }

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}">
  <rect width="{width}" height="{height}" fill="#fff8f8"/>
  {grid_lines}
  <text x="{label_x}" y="{label_y}" font-size="12" font-weight="bold" fill="#333">{lead_id}</text>
  <polyline points="{points}" fill="none" stroke="#000" stroke-width="1"/>
</svg>"#,
        width = width,
        height = height,
        grid_lines = grid_lines,
        label_x = padding + 2.0,
        label_y = padding + 12.0,
        lead_id = lead_id,
        points = points,
    )
}

/// Generate the full 12-lead ECG grid HTML (4 columns x 3 rows) plus a rhythm strip.
///
/// `lead_svgs` is a slice of (lead_id, svg_string) pairs.
pub fn generate_ecg_grid_html(lead_svgs: &[(String, String)]) -> String {
    let mut html = String::from(r#"<div class="ecg-grid">"#);

    // Standard 12-lead order: I, aVR, V1, V4 / II, aVL, V2, V5 / III, aVF, V3, V6
    let grid_order = [
        "I", "aVR", "V1", "V4",
        "II", "aVL", "V2", "V5",
        "III", "aVF", "V3", "V6",
    ];

    for lead_name in &grid_order {
        if let Some((_, svg_str)) = lead_svgs.iter().find(|(id, _)| id == lead_name) {
            html.push_str(&format!(
                r#"<div class="ecg-lead"><span class="ecg-lead-label">{lead_name}</span>{svg}</div>"#,
                lead_name = lead_name,
                svg = svg_str,
            ));
        }
    }

    html.push_str("</div>");

    // Rhythm strip (Lead II, full width)
    if let Some((_, svg_str)) = lead_svgs.iter().find(|(id, _)| id == "II") {
        html.push_str(&format!(
            r#"<div class="ecg-rhythm-strip"><span class="ecg-lead-label">II (Rhythm Strip)</span>{svg}</div>"#,
            svg = svg_str,
        ));
    }

    html
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test --test muse`
Expected: All 5 tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/muse/svg.rs tests/muse/ Cargo.toml
git commit -m "feat: add SVG waveform generation with ECG grid layout and unit tests"
```

---

### Task 5: MUSE Orchestration Module

**Files:**
- Modify: `src/muse/mod.rs`

- [ ] **Step 1: Implement src/muse/mod.rs**

```rust
pub mod svg;

use ge_healthcare_muse::io_xml;
use ge_healthcare_muse::waveform;
use ge_healthcare_muse::RestingEcg;
use serde_json::Value;

/// Parse a MUSE XML string and build a Tera template context as a JSON Value.
///
/// Returns the parsed RestingEcg data as a serde_json::Value suitable for
/// passing to `data!()` in the view layer.
pub fn parse_and_build_context(xml: &str) -> Result<Value, String> {
    let ecg: RestingEcg = io_xml::from_xml(xml).map_err(|e| format!("MUSE XML parse error: {e}"))?;

    // Patient demographics
    let patient = &ecg.patient_demographics;
    let patient_name = format!(
        "{} {}",
        patient.first_name.as_deref().unwrap_or(""),
        patient.last_name.as_deref().unwrap_or(""),
    )
    .trim()
    .to_string();

    // Test demographics
    let test_info = &ecg.test_demographics;

    // Measurements
    let measurements = &ecg.measurements;

    // Diagnosis statements
    let diagnosis_texts: Vec<String> = ecg
        .diagnosis
        .as_ref()
        .map(|d| d.statements.iter().map(|s| s.stmt_text.clone()).collect())
        .unwrap_or_default();

    // Waveform SVGs
    let mut lead_svgs: Vec<(String, String)> = Vec::new();
    for wf in &ecg.waveforms {
        let sample_rate = wf.sample_base;
        for lead in &wf.lead_data {
            match waveform::decode_waveform_data(lead) {
                Ok(samples) => {
                    let svg_str = svg::generate_lead_svg(
                        &samples,
                        sample_rate,
                        lead.amplitude_units_per_bit,
                        &lead.lead_id,
                    );
                    lead_svgs.push((lead.lead_id.clone(), svg_str));
                }
                Err(_) => continue,
            }
        }
    }

    let ecg_grid_html = svg::generate_ecg_grid_html(&lead_svgs);

    Ok(serde_json::json!({
        "patient_name": patient_name,
        "patient_id": patient.patient_id,
        "patient_age": patient.age.as_deref().unwrap_or("Unknown"),
        "patient_gender": patient.gender.as_deref().unwrap_or("Unknown"),
        "acquisition_date": test_info.acquisition_date,
        "acquisition_time": test_info.acquisition_time,
        "site_name": test_info.site_name.as_deref().unwrap_or("Unknown"),
        "acquisition_device": test_info.acquisition_device,
        "ventricular_rate": measurements.as_ref().and_then(|m| m.ventricular_rate.as_deref()).unwrap_or("—"),
        "atrial_rate": measurements.as_ref().and_then(|m| m.atrial_rate.as_deref()).unwrap_or("—"),
        "pr_interval": measurements.as_ref().and_then(|m| m.pr_interval.as_deref()).unwrap_or("—"),
        "qrs_duration": measurements.as_ref().and_then(|m| m.qrs_duration.as_deref()).unwrap_or("—"),
        "qt_interval": measurements.as_ref().and_then(|m| m.qt_interval.as_deref()).unwrap_or("—"),
        "qt_corrected": measurements.as_ref().and_then(|m| m.qt_corrected.as_deref()).unwrap_or("—"),
        "p_axis": measurements.as_ref().and_then(|m| m.p_axis.as_deref()).unwrap_or("—"),
        "r_axis": measurements.as_ref().and_then(|m| m.r_axis.as_deref()).unwrap_or("—"),
        "t_axis": measurements.as_ref().and_then(|m| m.t_axis.as_deref()).unwrap_or("—"),
        "diagnosis_texts": diagnosis_texts,
        "ecg_grid_html": ecg_grid_html,
    }))
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build`
Expected: Compiles successfully.

- [ ] **Step 3: Commit**

```bash
git add src/muse/mod.rs
git commit -m "feat: add MUSE orchestration module — XML parse, waveform decode, context builder"
```

---

### Task 6: Upload Controller + Result/Error Templates

**Files:**
- Modify: `src/controllers/upload.rs`
- Modify: `src/views/upload.rs`
- Create: `assets/views/upload/results.html`
- Create: `assets/views/upload/error.html`

- [ ] **Step 1: Create assets/views/upload/error.html**

```html
<div class="error-alert">
    <strong>Error:</strong> {{ message }}
</div>
```

- [ ] **Step 2: Create assets/views/upload/results.html**

```html
<div class="results-section">
    <h2>Patient Demographics</h2>
    <table>
        <tr><th>Name</th><td>{{ patient_name }}</td></tr>
        <tr><th>Patient ID</th><td>{{ patient_id }}</td></tr>
        <tr><th>Age</th><td>{{ patient_age }}</td></tr>
        <tr><th>Gender</th><td>{{ patient_gender }}</td></tr>
    </table>
</div>

<div class="results-section">
    <h2>Test Information</h2>
    <table>
        <tr><th>Date</th><td>{{ acquisition_date }}</td></tr>
        <tr><th>Time</th><td>{{ acquisition_time }}</td></tr>
        <tr><th>Location</th><td>{{ site_name }}</td></tr>
        <tr><th>Device</th><td>{{ acquisition_device }}</td></tr>
    </table>
</div>

<div class="results-section">
    <h2>Measurements</h2>
    <table>
        <tr><th>Ventricular Rate</th><td>{{ ventricular_rate }} bpm</td></tr>
        <tr><th>Atrial Rate</th><td>{{ atrial_rate }} bpm</td></tr>
        <tr><th>PR Interval</th><td>{{ pr_interval }} ms</td></tr>
        <tr><th>QRS Duration</th><td>{{ qrs_duration }} ms</td></tr>
        <tr><th>QT Interval</th><td>{{ qt_interval }} ms</td></tr>
        <tr><th>QTc</th><td>{{ qt_corrected }} ms</td></tr>
        <tr><th>P Axis</th><td>{{ p_axis }}°</td></tr>
        <tr><th>R Axis</th><td>{{ r_axis }}°</td></tr>
        <tr><th>T Axis</th><td>{{ t_axis }}°</td></tr>
    </table>
</div>

{% if diagnosis_texts | length > 0 %}
<div class="results-section" x-data="{ open: true }">
    <h2 @click="open = !open" style="cursor: pointer;">
        Diagnosis <span x-text="open ? '▼' : '▶'"></span>
    </h2>
    <ul class="diagnosis-list" x-show="open">
        {% for text in diagnosis_texts %}
        <li>{{ text }}</li>
        {% endfor %}
    </ul>
</div>
{% endif %}

<div class="results-section" x-data="{ open: true }">
    <h2 @click="open = !open" style="cursor: pointer;">
        12-Lead ECG Waveforms <span x-text="open ? '▼' : '▶'"></span>
    </h2>
    <div x-show="open">
        {{ ecg_grid_html | safe }}
    </div>
</div>
```

- [ ] **Step 3: Implement src/views/upload.rs**

```rust
use loco_rs::prelude::*;
use serde_json::Value;

pub fn results(v: impl ViewRenderer, data: Value) -> Result<impl IntoResponse> {
    format::render().view(&v, "upload/results.html", data)
}

pub fn error(v: impl ViewRenderer, message: &str) -> Result<impl IntoResponse> {
    format::render().view(&v, "upload/error.html", data!({"message": message}))
}
```

- [ ] **Step 4: Implement src/controllers/upload.rs**

```rust
use axum::extract::Multipart;
use loco_rs::{
    controller::views::{engines::TeraView, ViewEngine},
    prelude::*,
};

use crate::muse;
use crate::views;

const MAX_FILE_SIZE: usize = 10 * 1024 * 1024; // 10 MB

pub fn routes() -> Routes {
    Routes::new()
        .prefix("upload")
        .add("/", post(handle_upload))
}

async fn handle_upload(
    ViewEngine(v): ViewEngine<TeraView>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse> {
    // Extract file bytes from multipart
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| Error::string(&e.to_string()))?
    {
        if field.name() == Some("file") {
            let data = field
                .bytes()
                .await
                .map_err(|e| Error::string(&e.to_string()))?;
            file_bytes = Some(data.to_vec());
            break;
        }
    }

    let bytes = match file_bytes {
        Some(b) => b,
        None => return views::upload::error(v, "No file was uploaded. Please select a MUSE XML file."),
    };

    // Validation 1: non-empty
    if bytes.is_empty() {
        return views::upload::error(v, "File is empty. Please select a MUSE XML file.");
    }

    // Validation 2: size limit
    if bytes.len() > MAX_FILE_SIZE {
        return views::upload::error(
            v,
            &format!(
                "File exceeds {} MB limit. Your file is {:.1} MB.",
                MAX_FILE_SIZE / (1024 * 1024),
                bytes.len() as f64 / (1024.0 * 1024.0)
            ),
        );
    }

    // Validation 3: parse XML
    let xml = match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(_) => {
            return views::upload::error(v, "File is not valid UTF-8 text. Please upload a MUSE XML file.");
        }
    };

    let context = match muse::parse_and_build_context(&xml) {
        Ok(ctx) => ctx,
        Err(e) => {
            return views::upload::error(v, &format!("File is not a valid GE MUSE XML file. {e}"));
        }
    };

    views::upload::results(v, context)
}
```

- [ ] **Step 5: Verify it compiles**

Run: `cargo build`
Expected: Compiles successfully.

- [ ] **Step 6: Commit**

```bash
git add src/controllers/upload.rs src/views/upload.rs assets/views/upload/
git commit -m "feat: add upload controller with validation, results and error templates"
```

---

### Task 7: Integration Tests

**Files:**
- Create: `tests/requests/mod.rs`
- Create: `tests/requests/upload_test.rs`

- [ ] **Step 1: Create tests/requests/mod.rs**

```rust
mod upload_test;
```

Add to `Cargo.toml`:
```toml
[[test]]
name = "requests"
path = "tests/requests/mod.rs"
```

- [ ] **Step 2: Create tests/requests/upload_test.rs**

```rust
use assertables::*;
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use loco_rs::testing;
use ge_healthcare_muse_full_stack_with_rust_axum_loco_htmx_alpine::app::App;
use tower::ServiceExt;

/// Helper to build a multipart request with the given file content.
fn build_multipart_request(file_content: &[u8], filename: &str) -> Request<Body> {
    let boundary = "----TestBoundary123456";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/xml\r\n\r\n"
    );
    let mut body_bytes = body.into_bytes();
    body_bytes.extend_from_slice(file_content);
    body_bytes.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    Request::builder()
        .method(Method::POST)
        .uri("/upload")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body_bytes))
        .unwrap()
}

#[tokio::test]
async fn test_upload_valid_muse_xml() {
    let boot = testing::boot_test::<App>().await.unwrap();
    let app = boot.build_router().unwrap();

    let xml = std::fs::read("fixtures/sample_muse.xml").unwrap();
    let request = build_multipart_request(&xml, "sample_muse.xml");

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert_contains!(body_str, "Doe");
    assert_contains!(body_str, "ECG-2026-001");
    assert_contains!(body_str, "72");
}

#[tokio::test]
async fn test_upload_empty_file() {
    let boot = testing::boot_test::<App>().await.unwrap();
    let app = boot.build_router().unwrap();

    let request = build_multipart_request(b"", "empty.xml");

    let response = app.oneshot(request).await.unwrap();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert_contains!(body_str, "empty");
}

#[tokio::test]
async fn test_upload_invalid_xml() {
    let boot = testing::boot_test::<App>().await.unwrap();
    let app = boot.build_router().unwrap();

    let request = build_multipart_request(b"this is not xml at all", "garbage.xml");

    let response = app.oneshot(request).await.unwrap();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert_contains!(body_str, "not a valid");
}
```

- [ ] **Step 3: Run tests to verify they pass**

Run: `cargo test --test requests`
Expected: All 3 tests pass.

- [ ] **Step 4: Also run the full test suite**

Run: `cargo test`
Expected: All tests pass (SVG unit tests + integration tests).

- [ ] **Step 5: Run clippy**

Run: `cargo clippy`
Expected: No errors.

- [ ] **Step 6: Commit**

```bash
git add tests/requests/ Cargo.toml
git commit -m "feat: add integration tests for upload endpoint — valid, empty, invalid XML"
```

---

### Task 8: Final Verification

- [ ] **Step 1: Run the full test suite one final time**

Run: `cargo test`
Expected: All tests pass.

- [ ] **Step 2: Run clippy**

Run: `cargo clippy`
Expected: No warnings or errors.

- [ ] **Step 3: Build in release mode**

Run: `cargo build --release`
Expected: Builds successfully.

- [ ] **Step 4: Manual smoke test**

Run: `cargo loco start`
Expected: Server starts on port 5150.

Visit `http://localhost:5150/` — homepage with intro and upload form should render.
Upload `fixtures/sample_muse.xml` — results should display patient info, measurements, diagnosis.

- [ ] **Step 5: Commit any final fixes if needed**
