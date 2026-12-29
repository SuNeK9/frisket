//! Versioned report and diagnostic contracts (`frisket.report/v1`).

use crate::span::Span;
use serde::{Deserialize, Serialize};

/// Schema identifier for the Frisket JSON report.
pub const REPORT_SCHEMA: &str = "frisket.report/v1";

/// Diagnostic severity level.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// A deterministic, byte-exact source replacement tried before being offered.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Fix {
    pub description: String,
    pub span: Span,
    pub replacement: String,
}

/// A single diagnostic finding with stable code (`S0xx`, `R0xx`, `K0xx`, `L0xx`, `F0xx`, `C0xx`).
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub span: Option<Span>,
    pub fixes: Vec<Fix>,
}

/// Page-by-page structural readout ("The Document in Words").
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ReadingPage {
    pub page: u32,
    pub fill_percent: u8,
    pub summary: String,
}

/// Versioned top-level report returned by `frisket check`.
#[tauten::persisted]
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Report {
    pub schema: String,
    pub ok: bool,
    pub kit: String,
    pub pages: u32,
    pub errors: usize,
    pub warnings: usize,
    pub reading: Vec<ReadingPage>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Report {
    #[must_use]
    pub fn new(
        kit: String,
        pages: u32,
        reading: Vec<ReadingPage>,
        diagnostics: Vec<Diagnostic>,
    ) -> Self {
        let errors = diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count();
        let warnings = diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count();
        Self {
            schema: REPORT_SCHEMA.to_owned(),
            ok: errors == 0,
            kit,
            pages,
            errors,
            warnings,
            reading,
            diagnostics,
        }
    }
}
