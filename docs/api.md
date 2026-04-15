# API Reference

## Endpoints

### `GET /`

Renders the homepage with the MUSE introduction and file upload form.

**Response:** `200 OK` — Full HTML page

### `POST /upload`

Handles MUSE XML file upload, validates, parses, and returns results.

**Content-Type:** `multipart/form-data`

**Form Fields:**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `file` | file | Yes | MUSE XML file (max 10 MB) |

**Validation Chain:**

| Step | Check | Error Message |
|------|-------|---------------|
| 1 | File present in form | "No file was uploaded. Please select a MUSE XML file." |
| 2 | File non-empty | "File is empty. Please select a MUSE XML file." |
| 3 | File under 10 MB | "File exceeds 10 MB limit. Your file is X.X MB." |
| 4 | Valid UTF-8 | "File is not valid UTF-8 text. Please upload a MUSE XML file." |
| 5 | Valid MUSE XML | "File is not a valid GE MUSE XML file. {parse error}" |

**Success Response:** `200 OK` — HTML partial with parsed results:
- Patient demographics (name, ID, age, gender)
- Test information (date, time, site, device)
- ECG measurements (rates, intervals, axes)
- Diagnosis statements
- 12-lead ECG waveform SVGs

**Error Response:** `200 OK` — HTML partial with styled error alert

Both responses are HTML partials designed for HTMX injection into the `#results` div.

### `GET /static/*`

Serves static assets from `assets/static/`.

| Path | File |
|------|------|
| `/static/style.css` | Application stylesheet |

## Parsed Data Fields

The following fields are extracted from MUSE XML and displayed in results:

### Patient Demographics

| Field | XML Path | Template Variable |
|-------|----------|-------------------|
| Name | `PatientFirstName` + `PatientLastName` | `patient_name` |
| Patient ID | `PatientID` | `patient_id` |
| Age | `PatientAge` | `patient_age` |
| Gender | `Gender` | `patient_gender` |

### Test Information

| Field | XML Path | Template Variable |
|-------|----------|-------------------|
| Date | `AcquisitionDate` | `acquisition_date` |
| Time | `AcquisitionTime` | `acquisition_time` |
| Site | `SiteName` | `site_name` |
| Device | `AcquisitionDevice` | `acquisition_device` |

### Measurements

| Field | XML Path | Template Variable | Unit |
|-------|----------|-------------------|------|
| Ventricular Rate | `VentricularRate` | `ventricular_rate` | bpm |
| Atrial Rate | `AtrialRate` | `atrial_rate` | bpm |
| PR Interval | `PRInterval` | `pr_interval` | ms |
| QRS Duration | `QRSDuration` | `qrs_duration` | ms |
| QT Interval | `QTInterval` | `qt_interval` | ms |
| QTc | `QTCorrected` | `qt_corrected` | ms |
| P Axis | `PAxis` | `p_axis` | degrees |
| R Axis | `RAxis` | `r_axis` | degrees |
| T Axis | `TAxis` | `t_axis` | degrees |

### Diagnosis

| Field | XML Path | Template Variable |
|-------|----------|-------------------|
| Statements | `Diagnosis/DiagnosisStatement/StmtText` | `diagnosis_texts` (array) |

### Waveforms

| Field | Template Variable | Description |
|-------|-------------------|-------------|
| ECG Grid | `ecg_grid_html` | Complete 12-lead SVG grid (raw HTML) |
