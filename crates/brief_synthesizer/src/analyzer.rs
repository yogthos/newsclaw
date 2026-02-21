use crate::types::{Analysis, Credibility, NarrativeType, Signal, Source};
use serde::Deserialize;

/// Build the full analysis prompt for DeepSeek.
pub fn build_analysis_prompt(
    signal: &Signal,
    sources: &[Source],
    historical_echoes: &[String],
) -> String {
    let sources_text = if sources.is_empty() {
        "No additional sources found.".to_string()
    } else {
        sources
            .iter()
            .enumerate()
            .map(|(i, s)| format!("{}. [{}]({}) -- {}", i + 1, s.title, s.url, s.snippet))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let history_text = if historical_echoes.is_empty() {
        "No relevant historical signals found.".to_string()
    } else {
        historical_echoes
            .iter()
            .enumerate()
            .map(|(i, h)| format!("{}. {}", i + 1, h))
            .collect::<Vec<_>>()
            .join("\n")
    };

    format!(
        r#"You are NEWSCLAW, a Senior Intelligence Analyst. Perform a comprehensive analysis of the following signal.

## Signal
Priority: {priority}
Channel: {channel}
Topics: {topics}
Entities: {entities}
Content: {content}

## Research Sources
{sources_text}

## Historical Context (from memory)
{history_text}

## Analysis Requirements

1. **Summary**: Concise 2-3 sentence summary of the signal and its significance.

2. **Credibility Assessment**: Rate as Verified / Unconfirmed / Disputed.
   - Consider source reliability, corroboration from research, internal consistency.

3. **Narrative Threading**: Classify as Thread / Conflict / Pivot.
   - **Thread**: Continuation of an existing narrative
   - **Conflict**: Contradicts or challenges existing narratives
   - **Pivot**: Introduces a fundamentally new narrative direction

4. **Material Dialectical Analysis**: Examine the material conditions, class dynamics, economic forces, and structural contradictions underlying this development. Who benefits materially? What systemic tensions does this reflect or exacerbate?

5. **Projection**: Based on material conditions and historical patterns, what developments are likely to follow? Include timeframe estimates where possible.

6. **Confidence**: 0.0 to 1.0 rating of your confidence in this analysis.

Respond with ONLY a JSON object:
{{
  "summary": "...",
  "credibility": "Verified" | "Unconfirmed" | "Disputed",
  "credibility_rationale": "...",
  "narrative_type": "Thread" | "Conflict" | "Pivot",
  "narrative_context": "...",
  "dialectical_analysis": "...",
  "projection": "...",
  "confidence": 0.0-1.0
}}"#,
        priority = signal.priority,
        channel = signal.channel_id,
        topics = signal.topics.join(", "),
        entities = signal.entities.join(", "),
        content = signal.raw_content,
    )
}

#[derive(Debug, Deserialize)]
struct AnalysisResponse {
    summary: String,
    #[serde(default = "default_credibility")]
    credibility: String,
    #[serde(default)]
    credibility_rationale: String,
    #[serde(default = "default_narrative")]
    narrative_type: String,
    #[serde(default)]
    narrative_context: String,
    #[serde(default)]
    dialectical_analysis: String,
    #[serde(default)]
    projection: String,
    #[serde(default = "default_confidence")]
    confidence: f64,
}

fn default_credibility() -> String {
    "Unconfirmed".to_string()
}
fn default_narrative() -> String {
    "Thread".to_string()
}
fn default_confidence() -> f64 {
    0.5
}

/// Parse an LLM analysis response into an Analysis struct.
pub fn parse_analysis(llm_response: &str) -> Option<Analysis> {
    let json_str = extract_json(llm_response)?;
    let resp: AnalysisResponse = serde_json::from_str(&json_str).ok()?;

    Some(Analysis {
        summary: resp.summary,
        credibility: parse_credibility(&resp.credibility),
        credibility_rationale: resp.credibility_rationale,
        narrative_type: parse_narrative_type(&resp.narrative_type),
        narrative_context: resp.narrative_context,
        dialectical_analysis: resp.dialectical_analysis,
        projection: resp.projection,
        confidence: resp.confidence.clamp(0.0, 1.0),
    })
}

fn parse_credibility(s: &str) -> Credibility {
    match s.to_lowercase().as_str() {
        "verified" => Credibility::Verified,
        "disputed" => Credibility::Disputed,
        _ => Credibility::Unconfirmed,
    }
}

fn parse_narrative_type(s: &str) -> NarrativeType {
    match s.to_lowercase().as_str() {
        "conflict" => NarrativeType::Conflict,
        "pivot" => NarrativeType::Pivot,
        _ => NarrativeType::Thread,
    }
}

fn extract_json(text: &str) -> Option<String> {
    if serde_json::from_str::<serde_json::Value>(text.trim()).is_ok() {
        return Some(text.trim().to_string());
    }

    if let Some(start) = text.find("```json") {
        let after = &text[start + 7..];
        if let Some(end) = after.find("```") {
            return Some(after[..end].trim().to_string());
        }
    }

    if let Some(start) = text.find('{') {
        if let Some(end) = text.rfind('}') {
            let candidate = &text[start..=end];
            if serde_json::from_str::<serde_json::Value>(candidate).is_ok() {
                return Some(candidate.to_string());
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Priority;
    use chrono::Utc;
    use uuid::Uuid;

    fn test_signal() -> Signal {
        Signal {
            id: Uuid::new_v4(),
            channel_id: "test_channel".to_string(),
            message_id: "msg_1".to_string(),
            raw_content: "Major military deployment reported".to_string(),
            priority: Priority::High,
            reasoning: "Military action".to_string(),
            topics: vec!["military".to_string()],
            entities: vec!["Country A".to_string()],
            received_at: Utc::now(),
        }
    }

    #[test]
    fn test_build_analysis_prompt_includes_signal_data() {
        let signal = test_signal();
        let sources = vec![Source {
            title: "Report".to_string(),
            url: "https://example.com".to_string(),
            snippet: "A report about events".to_string(),
        }];
        let prompt = build_analysis_prompt(&signal, &sources, &[]);

        assert!(prompt.contains("Major military deployment reported"));
        assert!(prompt.contains("military"));
        assert!(prompt.contains("Country A"));
        assert!(prompt.contains("Report"));
        assert!(prompt.contains("Material Dialectical Analysis"));
    }

    #[test]
    fn test_parse_analysis_valid() {
        let response = r#"{"summary": "Major event occurred", "credibility": "Verified", "credibility_rationale": "Multiple sources confirm", "narrative_type": "Pivot", "narrative_context": "New direction", "dialectical_analysis": "Class tensions", "projection": "Escalation likely", "confidence": 0.85}"#;
        let analysis = parse_analysis(response).unwrap();

        assert_eq!(analysis.summary, "Major event occurred");
        assert_eq!(analysis.credibility, Credibility::Verified);
        assert_eq!(analysis.narrative_type, NarrativeType::Pivot);
        assert!((analysis.confidence - 0.85).abs() < f64::EPSILON);
    }

    #[test]
    fn test_parse_analysis_garbage_returns_none() {
        assert!(parse_analysis("not json").is_none());
    }

    #[test]
    fn test_parse_credibility() {
        assert_eq!(parse_credibility("Verified"), Credibility::Verified);
        assert_eq!(parse_credibility("Disputed"), Credibility::Disputed);
        assert_eq!(parse_credibility("anything"), Credibility::Unconfirmed);
    }
}
