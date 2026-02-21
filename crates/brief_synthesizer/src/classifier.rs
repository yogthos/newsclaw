use chrono::Utc;
use serde::Deserialize;
use uuid::Uuid;

use crate::types::{Priority, Signal};

/// Build a classification prompt for DeepSeek to evaluate a raw message.
pub fn build_classification_prompt(message: &str, channel_id: &str) -> String {
    format!(
        r#"Classify the following message from Telegram channel `{channel_id}`.

Determine the intelligence priority based on these criteria:
- **HIGH**: Breaking geopolitical events, military actions, major policy shifts, economic crises, verified incidents with immediate strategic implications
- **MEDIUM**: Significant developments, policy announcements, notable diplomatic activity, confirmed reports with strategic relevance
- **LOW**: Background context, routine updates, minor developments, commentary from known analysts
- **NOISE**: Spam, off-topic, memes, duplicate information, unsubstantiated rumors without sourcing

Respond with ONLY a JSON object (no markdown, no commentary):
{{
  "priority": "HIGH" | "MEDIUM" | "LOW" | "NOISE",
  "reasoning": "Brief explanation of classification",
  "topics": ["primary_topic", "secondary_topic"],
  "entities": ["named entities mentioned"]
}}

Message:
---
{message}
---"#
    )
}

#[derive(Debug, Deserialize)]
struct ClassificationResponse {
    priority: String,
    #[serde(default)]
    reasoning: String,
    #[serde(default)]
    topics: Vec<String>,
    #[serde(default)]
    entities: Vec<String>,
}

/// Parse an LLM classification response into a Signal.
/// Uses lenient parsing: falls back to NOISE if JSON is malformed.
pub fn parse_classification(
    raw_content: &str,
    channel_id: &str,
    message_id: &str,
    llm_response: &str,
) -> Signal {
    let parsed = extract_json(llm_response)
        .and_then(|json_str| serde_json::from_str::<ClassificationResponse>(&json_str).ok());

    match parsed {
        Some(resp) => Signal {
            id: Uuid::new_v4(),
            channel_id: channel_id.to_string(),
            message_id: message_id.to_string(),
            raw_content: raw_content.to_string(),
            priority: parse_priority(&resp.priority),
            reasoning: resp.reasoning,
            topics: resp.topics,
            entities: resp.entities,
            received_at: Utc::now(),
        },
        None => {
            tracing::warn!("failed to parse classification response, defaulting to NOISE");
            Signal {
                id: Uuid::new_v4(),
                channel_id: channel_id.to_string(),
                message_id: message_id.to_string(),
                raw_content: raw_content.to_string(),
                priority: Priority::Noise,
                reasoning: "Failed to parse LLM classification".to_string(),
                topics: vec![],
                entities: vec![],
                received_at: Utc::now(),
            }
        }
    }
}

fn parse_priority(s: &str) -> Priority {
    match s.to_uppercase().as_str() {
        "HIGH" => Priority::High,
        "MEDIUM" => Priority::Medium,
        "LOW" => Priority::Low,
        _ => Priority::Noise,
    }
}

/// Extract JSON object from LLM response that may contain markdown fences or extra text.
fn extract_json(text: &str) -> Option<String> {
    // Try direct parse first
    if serde_json::from_str::<serde_json::Value>(text.trim()).is_ok() {
        return Some(text.trim().to_string());
    }

    // Try to find JSON between code fences
    if let Some(start) = text.find("```json") {
        let after = &text[start + 7..];
        if let Some(end) = after.find("```") {
            return Some(after[..end].trim().to_string());
        }
    }

    // Try to find JSON between curly braces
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

    #[test]
    fn test_build_classification_prompt_contains_message() {
        let prompt = build_classification_prompt("Breaking: major event", "channel_123");
        assert!(prompt.contains("Breaking: major event"));
        assert!(prompt.contains("channel_123"));
        assert!(prompt.contains("HIGH"));
        assert!(prompt.contains("NOISE"));
    }

    #[test]
    fn test_parse_classification_valid_json() {
        let llm_response = r#"{"priority": "HIGH", "reasoning": "Major event", "topics": ["geopolitics"], "entities": ["NATO"]}"#;
        let signal = parse_classification("raw msg", "ch1", "msg1", llm_response);
        assert_eq!(signal.priority, Priority::High);
        assert_eq!(signal.reasoning, "Major event");
        assert_eq!(signal.topics, vec!["geopolitics"]);
        assert_eq!(signal.entities, vec!["NATO"]);
    }

    #[test]
    fn test_parse_classification_with_code_fence() {
        let llm_response = r#"Here is the classification:
```json
{"priority": "MEDIUM", "reasoning": "Notable development", "topics": ["economy"], "entities": ["EU"]}
```"#;
        let signal = parse_classification("raw", "ch1", "msg1", llm_response);
        assert_eq!(signal.priority, Priority::Medium);
    }

    #[test]
    fn test_parse_classification_with_surrounding_text() {
        let llm_response = r#"After analyzing the message, I determine:
{"priority": "LOW", "reasoning": "Routine update", "topics": ["diplomacy"], "entities": []}
This is a routine matter."#;
        let signal = parse_classification("raw", "ch1", "msg1", llm_response);
        assert_eq!(signal.priority, Priority::Low);
    }

    #[test]
    fn test_parse_classification_garbage_falls_back_to_noise() {
        let signal = parse_classification("raw", "ch1", "msg1", "not json at all");
        assert_eq!(signal.priority, Priority::Noise);
        assert!(signal.reasoning.contains("Failed to parse"));
    }

    #[test]
    fn test_parse_priority_case_insensitive() {
        assert_eq!(parse_priority("high"), Priority::High);
        assert_eq!(parse_priority("High"), Priority::High);
        assert_eq!(parse_priority("HIGH"), Priority::High);
        assert_eq!(parse_priority("unknown"), Priority::Noise);
    }
}
