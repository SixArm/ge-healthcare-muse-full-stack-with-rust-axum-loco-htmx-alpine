# GE HealthCare MUSE Web App — Plan

> Full implementation plan: [docs/superpowers/plans/2026-04-14-ge-muse-web-app.md](docs/superpowers/plans/2026-04-14-ge-muse-web-app.md)
> Design spec: [docs/superpowers/specs/2026-04-14-ge-muse-web-app-design.md](docs/superpowers/specs/2026-04-14-ge-muse-web-app-design.md)

## Goal

Build a server-rendered web app that uploads, parses, and displays GE HealthCare MUSE ECG XML files with 12-lead SVG waveform rendering.

## Architecture

Loco 0.16 framework (no database) with Tera templates. File upload via HTMX multipart POST, parsing via `ge-healthcare-muse` crate, server-side SVG waveform generation. Alpine.js for client-side interactivity.

## Tech Stack

Rust (Edition 2024), Loco 0.16, axum 0.8, Tera, ge-healthcare-muse 0.1, HTMX 2.0.8, Alpine.js 3.14.8, Assertables 9.8

## Tasks Overview

| # | Task | Description |
|---|------|-------------|
| 1 | Project Scaffolding | Cargo.toml, Loco config, App trait, view engine initializer, stub modules |
| 2 | Base Template + Homepage | Base layout (HTMX/Alpine CDN), homepage with MUSE intro + upload form |
| 3 | Mock MUSE XML Fixture | Realistic sample XML for testing |
| 4 | SVG Waveform Generation | `muse::svg` module with ECG grid layout + unit tests |
| 5 | MUSE Orchestration | `muse::parse_and_build_context` — XML parse, waveform decode, template context |
| 6 | Upload Controller + Templates | POST /upload with validation, results.html, error.html |
| 7 | Integration Tests | Upload endpoint tests: valid, empty, invalid XML |
| 8 | Final Verification | Full test suite, clippy, release build, smoke test |
