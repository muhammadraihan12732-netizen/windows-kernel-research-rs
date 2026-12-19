use crate::models::{Finding, Severity};

pub fn severity_weight(severity: &Severity) -> u32 {
    match severity {
        Severity::Critical => 40,
        Severity::High => 25,
        Severity::Medium => 12,
        Severity::Low => 5,
        Severity::Informational => 1,
    }
}

pub fn calculate_score(findings: &[Finding]) -> u32 {
    findings.iter().fold(0u32, |total, item| {
        let confidence = u32::from(item.confidence.min(100));
        total
            .saturating_add(severity_weight(&item.severity) * confidence / 100)
            .min(100)
    })
}

pub fn score_interpretation(score: u32) -> &'static str {
    match score {
        0..=9 => "LOW_REVIEW_PRIORITY",
        10..=29 => "MODERATE_REVIEW_PRIORITY",
        30..=59 => "HIGH_REVIEW_PRIORITY",
        _ => "URGENT_MANUAL_REVIEW",
    }
}
