use std::collections::HashMap;

use crate::types::{Priority, PriorityBreakdown, Signal};

/// Build a prompt for DeepSeek to synthesize a group of signals on a topic into a digest section.
pub fn build_digest_synthesis_prompt(topic: &str, signals: &[Signal]) -> String {
    let signal_summaries = signals
        .iter()
        .enumerate()
        .map(|(i, s)| {
            format!(
                "{}. [{}] ({}): {}",
                i + 1,
                s.priority,
                s.received_at.format("%H:%M UTC"),
                truncate(&s.raw_content, 200),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"You are NEWSCLAW, a Senior Intelligence Analyst. Synthesize the following {count} signals on the topic "{topic}" into a coherent digest section.

## Signals
{signal_summaries}

## Requirements
1. Provide a 3-5 sentence synthesis that identifies the key narrative thread
2. Note any contradictions or evolving developments
3. Highlight the most significant signal and explain why
4. Apply material dialectical analysis to identify underlying structural forces

Respond with a plain text synthesis (no JSON, no markdown headers). Be concise and analytical."#,
        count = signals.len(),
    )
}

/// Group signals by their primary topic.
pub fn group_signals_by_topic(signals: &[Signal]) -> Vec<(String, Vec<Signal>)> {
    let mut groups: HashMap<String, Vec<Signal>> = HashMap::new();

    for signal in signals {
        let topic = signal
            .topics
            .first()
            .cloned()
            .unwrap_or_else(|| "uncategorized".to_string());
        groups.entry(topic).or_default().push(signal.clone());
    }

    let mut sorted: Vec<(String, Vec<Signal>)> = groups.into_iter().collect();
    // Sort by number of signals descending, then alphabetically
    sorted.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    sorted
}

/// Compute priority breakdown statistics.
pub fn priority_breakdown(signals: &[Signal]) -> PriorityBreakdown {
    let mut breakdown = PriorityBreakdown {
        high: 0,
        medium: 0,
        low: 0,
        noise: 0,
    };

    for signal in signals {
        match signal.priority {
            Priority::High => breakdown.high += 1,
            Priority::Medium => breakdown.medium += 1,
            Priority::Low => breakdown.low += 1,
            Priority::Noise => breakdown.noise += 1,
        }
    }

    breakdown
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    fn make_signal(priority: Priority, topics: Vec<&str>, content: &str) -> Signal {
        Signal {
            id: Uuid::new_v4(),
            channel_id: "ch1".to_string(),
            message_id: "m1".to_string(),
            raw_content: content.to_string(),
            priority,
            reasoning: "test".to_string(),
            topics: topics.into_iter().map(String::from).collect(),
            entities: vec![],
            received_at: Utc::now(),
        }
    }

    #[test]
    fn test_group_signals_by_topic() {
        let signals = vec![
            make_signal(Priority::High, vec!["military"], "Signal A"),
            make_signal(Priority::Medium, vec!["economy"], "Signal B"),
            make_signal(Priority::Low, vec!["military"], "Signal C"),
            make_signal(Priority::High, vec!["military"], "Signal D"),
        ];

        let groups = group_signals_by_topic(&signals);

        assert_eq!(groups.len(), 2);
        // "military" has 3 signals, should come first
        assert_eq!(groups[0].0, "military");
        assert_eq!(groups[0].1.len(), 3);
        assert_eq!(groups[1].0, "economy");
        assert_eq!(groups[1].1.len(), 1);
    }

    #[test]
    fn test_group_empty_topics_uses_uncategorized() {
        let signals = vec![make_signal(Priority::Low, vec![], "No topic")];
        let groups = group_signals_by_topic(&signals);
        assert_eq!(groups[0].0, "uncategorized");
    }

    #[test]
    fn test_priority_breakdown() {
        let signals = vec![
            make_signal(Priority::High, vec!["a"], "1"),
            make_signal(Priority::High, vec!["a"], "2"),
            make_signal(Priority::Medium, vec!["a"], "3"),
            make_signal(Priority::Low, vec!["a"], "4"),
            make_signal(Priority::Noise, vec!["a"], "5"),
            make_signal(Priority::Noise, vec!["a"], "6"),
            make_signal(Priority::Noise, vec!["a"], "7"),
        ];

        let pb = priority_breakdown(&signals);
        assert_eq!(pb.high, 2);
        assert_eq!(pb.medium, 1);
        assert_eq!(pb.low, 1);
        assert_eq!(pb.noise, 3);
    }

    #[test]
    fn test_build_digest_synthesis_prompt() {
        let signals = vec![
            make_signal(Priority::High, vec!["conflict"], "Major battle reported"),
            make_signal(Priority::Medium, vec!["conflict"], "Diplomatic talks stall"),
        ];

        let prompt = build_digest_synthesis_prompt("conflict", &signals);
        assert!(prompt.contains("conflict"));
        assert!(prompt.contains("Major battle reported"));
        assert!(prompt.contains("Diplomatic talks stall"));
        assert!(prompt.contains("material dialectical analysis"));
    }
}
