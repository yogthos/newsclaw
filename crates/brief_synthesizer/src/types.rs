use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Priority {
    Noise,
    Low,
    Medium,
    High,
}

impl std::fmt::Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Priority::Noise => write!(f, "NOISE"),
            Priority::Low => write!(f, "LOW"),
            Priority::Medium => write!(f, "MEDIUM"),
            Priority::High => write!(f, "HIGH"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Credibility {
    Verified,
    Unconfirmed,
    Disputed,
}

impl std::fmt::Display for Credibility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Credibility::Verified => write!(f, "Verified"),
            Credibility::Unconfirmed => write!(f, "Unconfirmed"),
            Credibility::Disputed => write!(f, "Disputed"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NarrativeType {
    Thread,
    Conflict,
    Pivot,
}

impl std::fmt::Display for NarrativeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NarrativeType::Thread => write!(f, "Thread"),
            NarrativeType::Conflict => write!(f, "Conflict"),
            NarrativeType::Pivot => write!(f, "Pivot"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub id: Uuid,
    pub channel_id: String,
    pub message_id: String,
    pub raw_content: String,
    pub priority: Priority,
    pub reasoning: String,
    pub topics: Vec<String>,
    pub entities: Vec<String>,
    pub received_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Research {
    pub query: String,
    pub sources: Vec<Source>,
    pub full_articles: Vec<FullArticle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullArticle {
    pub url: String,
    pub title: String,
    pub content: String,
    pub word_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub summary: String,
    pub credibility: Credibility,
    pub credibility_rationale: String,
    pub narrative_type: NarrativeType,
    pub narrative_context: String,
    pub dialectical_analysis: String,
    pub projection: String,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Brief {
    pub id: Uuid,
    pub signal: Signal,
    pub research: Research,
    pub analysis: Analysis,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DigestSection {
    pub topic: String,
    pub signals: Vec<Signal>,
    pub synthesis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriorityBreakdown {
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub noise: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Digest {
    pub id: Uuid,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub sections: Vec<DigestSection>,
    pub priority_breakdown: PriorityBreakdown,
    pub generated_at: DateTime<Utc>,
}
