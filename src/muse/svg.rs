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

    // Suppress unused variable warning — sample_rate is part of the public API for future use.
    let _ = sample_rate;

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
            "<line x1=\"{x:.1}\" y1=\"{p}\" x2=\"{x:.1}\" y2=\"{h:.1}\" stroke=\"#fcc\" stroke-width=\"0.5\"/>",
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
            "<line x1=\"{p}\" y1=\"{y:.1}\" x2=\"{w:.1}\" y2=\"{y:.1}\" stroke=\"#fcc\" stroke-width=\"0.5\"/>",
            p = padding,
            y = y,
            w = width - padding,
        ));
        y += grid_spacing;
    }

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\">\n  <rect width=\"{width}\" height=\"{height}\" fill=\"#fff8f8\"/>\n  {grid_lines}\n  <text x=\"{label_x}\" y=\"{label_y}\" font-size=\"12\" font-weight=\"bold\" fill=\"#333\">{lead_id}</text>\n  <polyline points=\"{points}\" fill=\"none\" stroke=\"#000\" stroke-width=\"1\"/>\n</svg>",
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
