# GE HealthCare MUSE XML Format

## Overview

GE HealthCare MUSE is a cardiology information system that stores, retrieves, and analyzes resting 12-lead ECG (electrocardiogram) recordings. ECG data is exported in a proprietary XML format.

## XML Structure

A MUSE XML file has a `<RestingECG>` root element containing:

```xml
<RestingECG>
  <PatientDemographics>...</PatientDemographics>
  <TestDemographics>...</TestDemographics>
  <Diagnosis>...</Diagnosis>
  <RestingECGMeasurements>...</RestingECGMeasurements>
  <Waveform>...</Waveform>
</RestingECG>
```

### Patient Demographics

Patient identification and demographic data:

| Element | Description | Example |
|---------|-------------|---------|
| `PatientID` | Patient identifier | `ECG-2026-001` |
| `PatientFirstName` | First name | `John` |
| `PatientLastName` | Last name | `Doe` |
| `PatientAge` | Age with unit | `55 Years` |
| `DateofBirth` | Date of birth | `01-15-1971` |
| `Gender` | Patient gender | `MALE` |

### Test Demographics

ECG acquisition metadata:

| Element | Description | Example |
|---------|-------------|---------|
| `DataType` | Type of recording | `RESTING` |
| `SiteName` | Acquisition location | `Cardiology Lab` |
| `AcquisitionDevice` | Device identifier | `MUSE-CART-001` |
| `AcquisitionDate` | Date of recording | `01-15-2026` |
| `AcquisitionTime` | Time of recording | `14:30:00` |
| `Status` | Confirmation status | `CONFIRMED` |

### Diagnosis

One or more diagnostic statements:

```xml
<Diagnosis>
  <DiagnosisStatement>
    <StmtFlag>ENDSLINE</StmtFlag>
    <StmtText>Normal sinus rhythm</StmtText>
  </DiagnosisStatement>
</Diagnosis>
```

### Measurements

Computed ECG measurements:

| Element | Description | Unit |
|---------|-------------|------|
| `VentricularRate` | Ventricular heart rate | bpm |
| `AtrialRate` | Atrial heart rate | bpm |
| `PRInterval` | PR interval | ms |
| `QRSDuration` | QRS complex duration | ms |
| `QTInterval` | QT interval | ms |
| `QTCorrected` | Corrected QT interval | ms |
| `PAxis` | P-wave axis | degrees |
| `RAxis` | R-wave (QRS) axis | degrees |
| `TAxis` | T-wave axis | degrees |

### Waveform Data

ECG waveform data for each lead:

| Element | Description | Example |
|---------|-------------|---------|
| `WaveformType` | Type of waveform | `Rhythm` |
| `NumberofLeads` | Number of leads | `12` |
| `SampleBase` | Sample rate (Hz) | `500` |
| `SampleType` | Sample data type | `SHORT` |

Each lead's waveform data is base64-encoded and includes:
- `LeadID` — Lead identifier (I, II, III, aVR, aVL, aVF, V1–V6)
- `AmplitudeUnitsPerBit` — Conversion factor from ADC units to microvolts
- `WaveFormData` — Base64-encoded waveform samples

## Standard 12-Lead Layout

ECG waveforms are displayed in a standard 4-column by 3-row grid:

| Column 1 | Column 2 | Column 3 | Column 4 |
|----------|----------|----------|----------|
| I | aVR | V1 | V4 |
| II | aVL | V2 | V5 |
| III | aVF | V3 | V6 |

Lead II is additionally displayed as a full-width rhythm strip below the grid.

## Parsing Library

This application uses the [`ge-healthcare-muse`](https://crates.io/crates/ge-healthcare-muse) Rust crate for XML parsing and waveform decoding. Key types:

- `RestingEcg` — Root parsed structure
- `PatientDemographics` — Patient data
- `TestDemographics` — Acquisition metadata
- `Diagnosis` / `DiagnosisStatement` — Diagnostic statements
- `RestingEcgMeasurements` — Computed measurements
- `Waveform` / `LeadData` — Waveform metadata and samples

The crate's `io_xml::from_xml()` function parses XML strings into `RestingEcg`, and `waveform::decode_waveform_data()` decodes base64 lead data into `i16` sample vectors.
