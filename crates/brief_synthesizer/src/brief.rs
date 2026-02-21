use crate::types::{Brief, Digest};

/// Format a mini-brief for a HIGH priority signal (real-time delivery).
pub fn format_mini_brief(brief: &Brief) -> String {
    let s = &brief.signal;
    let a = &brief.analysis;

    let sources_section = if brief.research.sources.is_empty() {
        String::new()
    } else {
        let list = brief
            .research
            .sources
            .iter()
            .map(|src| format!("- [{}]({})", src.title, src.url))
            .collect::<Vec<_>>()
            .join("\n");
        format!("\n## Sources\n{list}\n")
    };

    format!(
        r#"# SIGNAL: {priority}
**{timestamp}** | Channel: `{channel}` | Confidence: {confidence:.0}%

## Classification
**Priority**: {priority} | **Credibility**: {credibility} | **Narrative**: {narrative}
> {reasoning}

## Summary
{summary}

## Credibility Assessment
{credibility_rationale}

## Narrative Context
{narrative_context}

## Material Dialectical Analysis
{dialectical}

## Projection
{projection}
{sources_section}
---
*Signal ID: {id} | Generated: {generated}*"#,
        priority = s.priority,
        timestamp = s.received_at.format("%Y-%m-%d %H:%M UTC"),
        channel = s.channel_id,
        confidence = a.confidence * 100.0,
        credibility = a.credibility,
        narrative = a.narrative_type,
        reasoning = s.reasoning,
        summary = a.summary,
        credibility_rationale = a.credibility_rationale,
        narrative_context = a.narrative_context,
        dialectical = a.dialectical_analysis,
        projection = a.projection,
        id = brief.id,
        generated = brief.generated_at.format("%Y-%m-%d %H:%M UTC"),
    )
}

/// Format a periodic consolidated digest.
pub fn format_digest(digest: &Digest) -> String {
    let mut sections = String::new();

    for section in &digest.sections {
        let signal_list = section
            .signals
            .iter()
            .map(|s| format!("- **[{}]** {}", s.priority, truncate(&s.raw_content, 120)))
            .collect::<Vec<_>>()
            .join("\n");

        sections.push_str(&format!(
            r#"
## {topic}
{synthesis}

### Signals ({count})
{signal_list}
"#,
            topic = section.topic,
            synthesis = section.synthesis,
            count = section.signals.len(),
            signal_list = signal_list,
        ));
    }

    let pb = &digest.priority_breakdown;
    format!(
        r#"# NEWSCLAW DIGEST
**Period**: {start} -- {end}
**Generated**: {generated}

## Priority Breakdown
| HIGH | MEDIUM | LOW | NOISE |
|------|--------|-----|-------|
| {high} | {medium} | {low} | {noise} |
{sections}
---
*Digest ID: {id}*"#,
        start = digest.period_start.format("%Y-%m-%d %H:%M UTC"),
        end = digest.period_end.format("%Y-%m-%d %H:%M UTC"),
        generated = digest.generated_at.format("%Y-%m-%d %H:%M UTC"),
        high = pb.high,
        medium = pb.medium,
        low = pb.low,
        noise = pb.noise,
        sections = sections,
        id = digest.id,
    )
}

/// Generate a filename for a mini-brief.
pub fn brief_filename(brief: &Brief) -> String {
    format!(
        "brief-{}-{}.md",
        brief.signal.priority.to_string().to_lowercase(),
        brief.generated_at.format("%Y%m%d-%H%M%S"),
    )
}

/// Generate a filename for a digest.
pub fn digest_filename(digest: &Digest) -> String {
    format!(
        "digest-{}.md",
        digest.generated_at.format("%Y%m%d-%H%M%S"),
    )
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
    use crate::types::*;
    use chrono::Utc;
    use uuid::Uuid;

    fn test_brief() -> Brief {
        Brief {
            id: Uuid::new_v4(),
            signal: Signal {
                id: Uuid::new_v4(),
                channel_id: "test_ch".to_string(),
                message_id: "msg_1".to_string(),
                raw_content: "Breaking news content".to_string(),
                priority: Priority::High,
                reasoning: "Critical development".to_string(),
                topics: vec!["geopolitics".to_string()],
                entities: vec!["NATO".to_string()],
                received_at: Utc::now(),
            },
            research: Research {
                query: "test query".to_string(),
                sources: vec![Source {
                    title: "Example Source".to_string(),
                    url: "https://example.com".to_string(),
                    snippet: "relevant snippet".to_string(),
                }],
                full_articles: vec![],
            },
            analysis: Analysis {
                summary: "Major development occurred".to_string(),
                credibility: Credibility::Verified,
                credibility_rationale: "Multiple sources confirm".to_string(),
                narrative_type: NarrativeType::Pivot,
                narrative_context: "New strategic direction".to_string(),
                dialectical_analysis: "Class tensions intensifying".to_string(),
                projection: "Escalation likely within 48h".to_string(),
                confidence: 0.85,
            },
            generated_at: Utc::now(),
        }
    }

    #[test]
    fn test_format_mini_brief_contains_key_sections() {
        let brief = test_brief();
        let output = format_mini_brief(&brief);

        assert!(output.contains("SIGNAL: HIGH"));
        assert!(output.contains("Major development occurred"));
        assert!(output.contains("Material Dialectical Analysis"));
        assert!(output.contains("Class tensions intensifying"));
        assert!(output.contains("Projection"));
        assert!(output.contains("Example Source"));
        assert!(output.contains("85%"));
    }

    #[test]
    fn test_format_digest() {
        let digest = Digest {
            id: Uuid::new_v4(),
            period_start: Utc::now(),
            period_end: Utc::now(),
            sections: vec![DigestSection {
                topic: "Geopolitics".to_string(),
                signals: vec![Signal {
                    id: Uuid::new_v4(),
                    channel_id: "ch1".to_string(),
                    message_id: "m1".to_string(),
                    raw_content: "Test signal".to_string(),
                    priority: Priority::Medium,
                    reasoning: "Notable".to_string(),
                    topics: vec!["geopolitics".to_string()],
                    entities: vec![],
                    received_at: Utc::now(),
                }],
                synthesis: "Significant diplomatic activity observed.".to_string(),
            }],
            priority_breakdown: PriorityBreakdown {
                high: 1,
                medium: 3,
                low: 5,
                noise: 12,
            },
            generated_at: Utc::now(),
        };

        let output = format_digest(&digest);
        assert!(output.contains("NEWSCLAW DIGEST"));
        assert!(output.contains("Geopolitics"));
        assert!(output.contains("Significant diplomatic activity"));
        assert!(output.contains("| 1 | 3 | 5 | 12 |"));
    }

    #[test]
    fn test_brief_filename() {
        let brief = test_brief();
        let filename = brief_filename(&brief);
        assert!(filename.starts_with("brief-high-"));
        assert!(filename.ends_with(".md"));
    }

    #[test]
    fn test_digest_filename() {
        let digest = Digest {
            id: Uuid::new_v4(),
            period_start: Utc::now(),
            period_end: Utc::now(),
            sections: vec![],
            priority_breakdown: PriorityBreakdown {
                high: 0,
                medium: 0,
                low: 0,
                noise: 0,
            },
            generated_at: Utc::now(),
        };
        let filename = digest_filename(&digest);
        assert!(filename.starts_with("digest-"));
        assert!(filename.ends_with(".md"));
    }
}
