# Architecture

## Overview

This is a server-rendered Rust web application using the Loco framework (built on axum). It follows an MVC pattern with Tera templates for view rendering. The application is stateless — there is no database. Users upload MUSE XML files, the server parses them, generates SVG waveforms, and returns rendered HTML.

## System Architecture

```
┌─────────────┐     HTTP      ┌──────────────────────────────┐
│   Browser   │ ◄────────────►│   Loco / axum Server         │
│             │               │                              │
│  HTMX 2.0  │  POST /upload │  ┌────────────────────────┐  │
│  Alpine.js  │ ──multipart──►│  │ controllers::upload    │  │
│             │               │  │  • extract multipart   │  │
│             │               │  │  • validate file       │  │
│             │               │  └──────────┬─────────────┘  │
│             │               │             │                │
│             │               │  ┌──────────▼─────────────┐  │
│             │               │  │ muse::parse_and_build  │  │
│             │               │  │  • XML parse (crate)   │  │
│             │               │  │  • waveform decode     │  │
│             │               │  │  • SVG generation      │  │
│             │               │  └──────────┬─────────────┘  │
│             │               │             │                │
│             │  HTML partial  │  ┌──────────▼─────────────┐  │
│  #results   │ ◄─────────────│  │ views::upload::results │  │
│  (hx-target)│               │  │  • Tera template       │  │
│             │               │  └────────────────────────┘  │
└─────────────┘               └──────────────────────────────┘
```

## Module Structure

### `src/app.rs` — Application Entry Point

Implements the Loco `Hooks` trait:
- Registers the Tera ViewEngine initializer
- Mounts routes for `home` and `upload` controllers
- No database, no background workers

### `src/controllers/` — Request Handlers

- **`home.rs`** — `GET /` renders the homepage with MUSE intro and upload form
- **`upload.rs`** — `POST /upload` handles multipart file upload with a 4-step validation chain:
  1. File presence (non-empty)
  2. Size limit (10 MB)
  3. UTF-8 validity
  4. MUSE XML parse validity

### `src/muse/` — MUSE Processing

- **`mod.rs`** — `parse_and_build_context()` orchestrates the full pipeline: XML parse via `ge-healthcare-muse` crate, waveform decode, SVG generation, and template context assembly as `serde_json::Value`
- **`svg.rs`** — `generate_lead_svg()` creates individual lead SVGs with ECG grid lines; `generate_ecg_grid_html()` arranges 12 leads in standard 4x3 grid layout plus rhythm strip

### `src/views/` — Template Rendering

- **`home.rs`** — Renders `home/index.html`
- **`upload.rs`** — Renders `upload/results.html` (success) or `upload/error.html` (validation failure)

### `src/initializers/` — Startup

- **`view_engine.rs`** — Initializes Tera template engine and adds it as an axum extension layer

## Data Flow

### Upload Flow

1. User selects an XML file in the browser
2. Alpine.js shows filename preview
3. HTMX sends `POST /upload` with multipart form data
4. Controller extracts file bytes from multipart stream
5. Validation chain checks: non-empty → size limit → UTF-8 → XML parse
6. On failure: render `error.html` partial with message
7. On success: `muse::parse_and_build_context` builds template data
8. Tera renders `results.html` with demographics, measurements, diagnosis, SVG waveforms
9. HTMX injects the HTML partial into `#results` div (no full page reload)

### SVG Generation

Each ECG lead waveform is rendered as an individual SVG element:
- Fixed viewport: 400x150 pixels
- ECG grid lines at 20px spacing (simulating standard ECG paper)
- Amplitude scaled to ±1500µV range
- Waveform samples converted from ADC units via `amplitude_units_per_bit`
- Standard 12-lead grid layout: I/aVR/V1/V4, II/aVL/V2/V5, III/aVF/V3/V6
- Lead II rhythm strip rendered full-width below the grid

## Template Hierarchy

```
base.html                    ← Layout: <head>, HTMX/Alpine CDN, <body hx-boost>
├── home/index.html          ← {% extends "base.html" %} — intro + upload form
└── upload/
    ├── results.html         ← Partial (no extends) — injected into #results
    └── error.html           ← Partial (no extends) — injected into #results
```

Results and error templates are HTML partials (not full pages) because HTMX replaces only the `#results` div.

## Frontend Integration

### HTMX

- `hx-boost="true"` on `<body>` for SPA-like link navigation
- `hx-post="/upload"` with `hx-encoding="multipart/form-data"` for file upload
- `hx-target="#results"` for in-page partial replacement
- Loading indicator via `.htmx-indicator` class

### Alpine.js

- `x-data="{ fileName: '' }"` for filename preview on file input change
- `x-data="{ open: true }"` for collapsible diagnosis and waveform sections
- `x-show`, `x-text`, `@click` directives for client-side interactivity
