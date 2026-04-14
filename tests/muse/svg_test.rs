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
        assert_contains!(grid_html, *name);
    }
    assert_contains!(grid_html, "ecg-grid");
}
