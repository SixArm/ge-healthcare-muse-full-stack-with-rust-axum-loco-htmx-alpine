# GE HealthCare MUSE Web Application — Design Spec

## Overview

A server-rendered Rust web application that lets users upload GE HealthCare MUSE XML files, parses them, and displays patient demographics, test metadata, ECG measurements, diagnostic statements, and 12-lead waveform SVGs. No database — all processing is in-memory.

## Technology Stack

| Component | Version | Purpose |
|---|---|---|
| Rust | Edition 2024 | Language |
| Loco | 0.16 | Rails-like framework on axum |
| axum | 0.8 | Web framework (via Loco) |
| Tera | 1.20 | Server-side templates |
| ge-healthcare-muse | 0.1 | MUSE XML parsing crate |
| HTMX | 2.0.8 | AJAX navigation, file upload |
| Alpine.js | 3.14.8 | Client-side interactivity |
| Assertables | 9.8 | Test assertion macros |

## Architecture: Loco Full Framework

Uses Loco's full scaffold (controllers, views, Tera templates) but skips database migrations/models. File upload goes through a Loco controller, parsing uses the `ge-healthcare-muse` crate, results are rendered via Tera with server-side SVG waveforms.

## Project Structure

```
src/
  bin/main.rs                  # Loco boot entrypoint
  app.rs                       # Loco App trait implementation
  controllers/
    home.rs                    # GET / — homepage with intro + upload form
    upload.rs                  # POST /upload — receive file, parse, return results
    mod.rs
  views/
    home.rs                    # Render context for homepage
    upload.rs                  # Render context for results page
    mod.rs
  muse/
    mod.rs                     # Orchestration: parse XML, decode waveforms, build context
    svg.rs                     # Generate SVG paths from decoded waveform samples
  lib.rs                       # Module declarations
assets/
  static/                      # CSS if needed
templates/
  base.html                   # Base layout (HTMX + Alpine.js script tags, hx-boost)
  home.html                   # Homepage: intro text + upload form
  results.html                # Parsed results display with SVG waveforms
  error.html                  # Validation error display
config/
  development.yaml             # Loco config (port 5150, no DB)
  test.yaml
tests/
  muse/                        # Unit tests for SVG generation
  requests/                    # Integration tests for upload endpoint
fixtures/
  sample_muse.xml              # Realistic mock MUSE XML file
  generate_sample.rs           # Binary/test to generate the fixture
```

## Data Flow

```
User visits GET /
  → Loco controller renders home.html via Tera
  → Page shows GE MUSE intro text + file upload form
  → Form uses hx-post="/upload" hx-target="#results" hx-encoding="multipart/form-data"

User selects file and clicks Upload
  → POST /upload with multipart form data
  → Controller extracts file bytes
  → Validation (in order):
    1. File non-empty? → if not, render error.html partial (422)
    2. File ≤ 10 MB? → if not, render error.html partial (422)
    3. XML parses via ge_healthcare_muse::io_xml::from_xml()? → if not, render error.html partial (422)
  → Decode waveform data via decode_waveform_data() for each lead
  → Generate SVG for each lead
  → Render results.html partial with all data
  → HTMX swaps results into #results div (no full page reload)
```

## MUSE Parsing

Uses the `ge-healthcare-muse` crate — no custom parser.

**Key crate functions:**
- `from_xml(&str) -> Result<RestingEcg, MuseError>` — parse uploaded XML
- `decode_waveform_data(&LeadData) -> Result<Vec<i16>, MuseError>` — decode base64 lead samples
- `to_xml(&RestingEcg) -> Result<String, MuseError>` — used to generate the mock fixture

**Key types used directly:**
- `RestingEcg` — root struct
- `PatientDemographics` — patient_id, first_name, last_name, age, gender
- `TestDemographics` — acquisition_date, acquisition_time, site_name, acquisition_device
- `RestingEcgMeasurements` — ventricular_rate, pr_interval, qrs_duration, qt_interval, qt_corrected, p/r/t axis
- `Diagnosis` / `DiagnosisStatement` — diagnostic statements
- `Waveform` / `LeadData` — 12-lead waveform data with sample_base, amplitude_units_per_bit

**Custom code (`src/muse/`):**
- `svg.rs` — generate SVG from decoded `Vec<i16>` samples per lead, using `LeadData.amplitude_units_per_bit` and `Waveform.sample_base` for scaling (25mm/s time, 10mm/mV amplitude — standard ECG paper scale). Grid lines as background pattern.
- `mod.rs` — orchestration: call `from_xml`, decode waveforms, generate SVGs, build Tera template context.

## Templates & Frontend

**`templates/base.html`:**
- HTMX 2.0.8 and Alpine.js 3.14.8 via CDN (defer)
- `<body hx-boost="true">` for SPA-like navigation
- Minimal CSS for ECG paper grid styling

**`templates/home.html`** (extends base):
- Intro paragraph about GE HealthCare MUSE system
- File upload form: `hx-post="/upload"` `hx-target="#results"` `hx-encoding="multipart/form-data"`
- Alpine.js `x-data` for filename preview before upload
- `<div id="results"></div>` swap target

**`templates/results.html`** (HTMX partial, no base):
- Patient Demographics: name, ID, age, gender
- Test Info: date, time, device, location
- Measurements table: HR, PR, QRS, QT, QTc, axes
- Diagnosis: statement list (if present)
- Waveforms: 12-lead SVG in standard 4x3 grid (I/II/III, aVR/aVL/aVF, V1-V3, V4-V6) plus Lead II rhythm strip
- Alpine.js `x-data` for expand/collapse on individual leads

**`templates/error.html`** (HTMX partial):
- Styled alert with validation error message

## Error Handling & Validation

Upload controller validation chain (in order):
1. **Empty file** — byte length > 0 → "File is empty. Please select a MUSE XML file."
2. **Size limit** — byte length ≤ 10 MB → "File exceeds 10 MB limit."
3. **XML parse** — `from_xml()` succeeds → "File is not a valid GE MUSE XML file." with error context

Each failure renders `error.html` partial with 422 status. HTMX swaps it into `#results`.

No panics or unwraps in controller code. All errors map to user-friendly HTML responses.

## Testing

**Unit tests (`tests/muse/`):**
- `svg_test.rs` — SVG generation from known sample data produces valid SVG with correct dimensions and path data
- Uses `assertables` crate

**Integration tests (`tests/requests/`):**
- `upload_test.rs`:
  - Upload valid `fixtures/sample_muse.xml` → 200, response contains patient name, measurements, SVG elements
  - Upload empty file → 422, error message
  - Upload oversized file → 422, size error
  - Upload non-XML garbage → 422, parse error

**Mock fixture:**
- `fixtures/generate_sample.rs` — uses `ge_healthcare_muse::io_xml::to_xml()` to produce `fixtures/sample_muse.xml` with realistic fictional data (John Doe, 72 bpm, standard 12-lead with synthetic sine-wave waveforms)
