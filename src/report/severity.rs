use crate::intel::finding::{Confidence, Finding};
use ratatui::style::{Color, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Unscored,
}

impl Severity {
    pub const ALL: [Self; 5] = [
        Self::Critical,
        Self::High,
        Self::Medium,
        Self::Low,
        Self::Unscored,
    ];

    pub fn of(cvss: Option<f64>) -> Self {
        match cvss {
            Some(score) if score >= 9.0 => Self::Critical,
            Some(score) if score >= 7.0 => Self::High,
            Some(score) if score >= 4.0 => Self::Medium,
            Some(_) => Self::Low,
            None => Self::Unscored,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Critical => "CRITICAL",
            Self::High => "HIGH",
            Self::Medium => "MEDIUM",
            Self::Low => "LOW",
            Self::Unscored => "UNSCORED",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Self::Critical => Color::Red,
            Self::High => Color::LightRed,
            Self::Medium => Color::Yellow,
            Self::Low => Color::Blue,
            Self::Unscored => Color::Gray,
        }
    }

    pub fn badge(self) -> Style {
        let style = Style::new().bg(self.color());
        match self {
            Self::Medium | Self::Unscored => style.fg(Color::Black),
            _ => style.fg(Color::White).bold(),
        }
    }
}

pub fn is_weak(finding: &Finding) -> bool {
    finding.confidence == Confidence::NameOnly || finding.all_versions
}
