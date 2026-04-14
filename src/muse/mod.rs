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
    // Note: DiagnosisStatement uses `.text` field (not `.stmt_text`)
    let diagnosis_texts: Vec<String> = ecg
        .diagnosis
        .as_ref()
        .map(|d| d.statements.iter().map(|s| s.text.clone()).collect())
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
