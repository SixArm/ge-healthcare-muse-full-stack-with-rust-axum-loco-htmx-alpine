# Testing

## Running Tests

```sh
# All tests
cargo test

# SVG unit tests
cargo test --test muse

# Upload integration tests
cargo test --test requests

# With output
cargo test -- --nocapture

# Lint
cargo clippy
```

## Test Structure

```
tests/
├── muse/
│   ├── mod.rs              # Module declaration
│   └── svg_test.rs         # SVG generation unit tests
└── requests/
    ├── mod.rs              # Module declaration
    └── upload_test.rs      # Upload endpoint integration tests
```

## Unit Tests — SVG Generation

Located in `tests/muse/svg_test.rs`. Tests the `muse::svg` module functions.

| Test | Description |
|------|-------------|
| `test_generate_lead_svg_contains_svg_element` | SVG output starts with `<svg` and contains `</svg>` |
| `test_generate_lead_svg_contains_lead_label` | Lead name (e.g., "V1") appears in SVG text element |
| `test_generate_lead_svg_contains_polyline` | Waveform rendered as `<polyline>` element |
| `test_generate_lead_svg_has_grid_lines` | ECG grid rendered with `<line>` elements |
| `test_generate_ecg_grid_html_contains_all_leads` | 12-lead grid HTML contains all lead names and `ecg-grid` class |

These tests use the [`assertables`](https://crates.io/crates/assertables) crate for readable assertions (`assert_starts_with!`, `assert_contains!`).

## Integration Tests — Upload Endpoint

Located in `tests/requests/upload_test.rs`. Tests the full HTTP request/response cycle.

| Test | Description |
|------|-------------|
| `test_upload_valid_muse_xml` | Upload `fixtures/sample_muse.xml` → response contains patient name, ID, heart rate |
| `test_upload_empty_file` | Upload empty file → response contains "empty" error |
| `test_upload_invalid_xml` | Upload non-XML content → response contains "not a valid" error |

These tests use:
- `loco_rs::testing::prelude::request` to boot the full Loco app context
- `axum_test::multipart` for constructing multipart form requests
- `assertables::assert_contains!` for response body assertions

## Test Configuration

Tests use `config/test.yaml`:
- Logging is disabled for clean test output
- Static assets `must_exist` is false (not needed for endpoint tests)
- Same port/binding as development

## Adding Tests

### New Unit Test

1. Add test function to the relevant test file (e.g., `tests/muse/svg_test.rs`)
2. Use `#[test]` attribute
3. Run with `cargo test --test muse`

### New Integration Test

1. Add test function to `tests/requests/upload_test.rs` (or create a new file and add it to `mod.rs`)
2. Use `#[tokio::test]` attribute with `request::<App, _, _>` wrapper
3. Run with `cargo test --test requests`

### New Test Module

1. Create `tests/<name>/mod.rs` with submodule declarations
2. Add `[[test]]` entry to `Cargo.toml`:
   ```toml
   [[test]]
   name = "<name>"
   path = "tests/<name>/mod.rs"
   ```
