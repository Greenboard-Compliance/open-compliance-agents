use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::catalog::serialize_catalog_from_agents;
use crate::schema::{
    extract_fenced_block, is_valid_cadence, is_valid_category, load_agent_files, split_sections,
    AgentFile, SUMMARY_MAX_LENGTH, SUMMARY_MIN_LENGTH, TITLE_MAX_LENGTH,
};

const REQUIRED_STRING_FIELDS: &[&str] = &[
    "title", "slug", "category", "summary", "cadence", "version", "license", "updated",
];

const REQUIRED_SECTIONS: &[&str] = &[
    "what it does",
    "before you start",
    "how it works",
    "prompt",
    "faq",
];

const FORBIDDEN_PATTERNS: &[(&str, &str)] = &[
    ("placeholder copy", "/placeholder copy/i"),
    ("greenboardgo", "/greenboardgo/i"),
];

const CADENCE_LEAD_WORDS: &[&str] = &[
    "daily",
    "weekly",
    "monthly",
    "quarterly",
    "annual",
    "annually",
    "event-driven",
    "real-time",
    "on-request",
    "submission-triggered",
];

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn contains_word_ci(haystack: &str, needle: &str) -> bool {
    let lower = haystack.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let needle_len = needle.len();
    let mut start = 0;

    while let Some(rel) = lower[start..].find(needle) {
        let idx = start + rel;
        let left_ok = idx == 0 || !is_word_byte(bytes[idx - 1]);
        let right_idx = idx + needle_len;
        let right_ok = right_idx == bytes.len() || !is_word_byte(bytes[right_idx]);
        if left_ok && right_ok {
            return true;
        }
        start = idx + 1;
    }

    false
}

fn is_valid_slug(slug: &str) -> bool {
    if slug.is_empty() {
        return false;
    }
    slug.split('-').all(|segment| {
        !segment.is_empty()
            && segment
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

fn is_valid_date(date: &str) -> bool {
    let b = date.as_bytes();
    b.len() == 10
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
}

fn has_cadence_lead(summary: &str) -> bool {
    let lower = summary.to_ascii_lowercase();
    let mut tokens = lower.split_whitespace();
    let Some(first) = tokens.next() else {
        return false;
    };
    if !CADENCE_LEAD_WORDS.contains(&first) {
        return false;
    }
    let Some(second) = tokens.next() else {
        return false;
    };
    let candidate = if second == "or" {
        if tokens.next().is_none() {
            return false;
        }
        match tokens.next() {
            Some(tok) => tok,
            None => return false,
        }
    } else {
        second
    };
    if !candidate.starts_with("agent") {
        return false;
    }
    let rest = &candidate.as_bytes()["agent".len()..];
    rest.is_empty() || !is_word_byte(rest[0])
}

fn mentions_upload_or_mcp(summary: &str) -> bool {
    contains_word_ci(summary, "upload file")
        || contains_word_ci(summary, "upload files")
        || contains_word_ci(summary, "mcp")
}

fn validate_agent(entry: &AgentFile, slugs: &mut HashSet<String>) -> Vec<String> {
    let mut file_errors = Vec::new();
    let data = &entry.data;

    for field in REQUIRED_STRING_FIELDS {
        let valid = data
            .get(*field)
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.trim().is_empty());
        if !valid {
            file_errors.push(format!("missing \"{field}\""));
        }
    }

    if let Some(title) = data.get("title").and_then(|v| v.as_str()) {
        let len = title.chars().count();
        if len > TITLE_MAX_LENGTH {
            file_errors.push(format!("title exceeds {TITLE_MAX_LENGTH} chars ({len})"));
        }
    }

    if let Some(slug) = data.get("slug").and_then(|v| v.as_str()) {
        if !is_valid_slug(slug) {
            file_errors.push(format!("invalid slug \"{slug}\""));
        }
        if format!("{slug}.md") != entry.file {
            file_errors.push(format!(
                "filename \"{}\" does not match slug \"{slug}\"",
                entry.file
            ));
        }
        if !slugs.insert(slug.to_string()) {
            file_errors.push(format!("duplicate slug \"{slug}\""));
        }
    }

    if let Some(category) = data.get("category").and_then(|v| v.as_str()) {
        if !is_valid_category(category) {
            file_errors.push(format!("invalid category \"{category}\""));
        }
    }

    if let Some(cadence) = data.get("cadence").and_then(|v| v.as_str()) {
        if !is_valid_cadence(cadence) {
            file_errors.push(format!("invalid cadence \"{cadence}\""));
        }
    }

    if let Some(summary) = data.get("summary").and_then(|v| v.as_str()) {
        let len = summary.chars().count();
        if len < SUMMARY_MIN_LENGTH {
            file_errors.push(format!(
                "summary too short ({len} < {SUMMARY_MIN_LENGTH} chars)"
            ));
        }
        if len > SUMMARY_MAX_LENGTH {
            file_errors.push(format!(
                "summary too long ({len} > {SUMMARY_MAX_LENGTH} chars)"
            ));
        }
        if has_cadence_lead(summary) {
            file_errors.push(
                "summary must describe the check directly without leading cadence/event boilerplate"
                    .to_string(),
            );
        }
        if mentions_upload_or_mcp(summary) {
            file_errors.push(
                "summary must stay tool-agnostic (do not mention file uploads or MCP)".to_string(),
            );
        }
    }

    if let Some(updated) = data.get("updated").and_then(|v| v.as_str()) {
        if !is_valid_date(updated) {
            file_errors.push(format!("updated \"{updated}\" must be YYYY-MM-DD"));
        }
    }

    let sections: HashMap<String, String> = split_sections(&entry.body, 2)
        .into_iter()
        .map(|s| (s.heading.to_lowercase(), s.content))
        .collect();

    for req in REQUIRED_SECTIONS {
        let present = sections.get(*req).is_some_and(|c| !c.is_empty());
        if !present {
            file_errors.push(format!("missing \"## {req}\" section"));
        }
    }

    let prompt_section = sections.get("prompt").map(String::as_str).unwrap_or("");
    match extract_fenced_block(prompt_section) {
        Some(block) if !block.trim().is_empty() => {
            if contains_word_ci(block, "greenboard") {
                file_errors.push(
                    "portable prompt inside \"## Prompt\" must not reference Greenboard"
                        .to_string(),
                );
            }
        }
        _ => {
            file_errors.push("missing fenced code block inside \"## Prompt\"".to_string());
        }
    }

    let faq_section = sections.get("faq").map(String::as_str).unwrap_or("");
    if split_sections(faq_section, 3).is_empty() {
        file_errors.push("missing ### questions inside \"## FAQ\"".to_string());
    }

    let raw_lower = entry.raw.to_ascii_lowercase();
    for (needle, label) in FORBIDDEN_PATTERNS {
        if raw_lower.contains(needle) {
            file_errors.push(format!(
                "forbidden internal/placeholder pattern matched: {label}"
            ));
        }
    }

    file_errors
}

pub fn validate_repo(root: &Path) -> Result<usize, Vec<String>> {
    let agents_dir = root.join("agents");
    let catalog_path = root.join("catalog.json");

    let entries = load_agent_files(&agents_dir).map_err(|err| vec![err.to_string()])?;
    if entries.is_empty() {
        return Err(vec!["No agent markdown files found in agents/".to_string()]);
    }

    let mut slugs = HashSet::new();
    let mut errors = Vec::new();

    for entry in &entries {
        let file_errors = validate_agent(entry, &mut slugs);
        if !file_errors.is_empty() {
            errors.push(format!("{}: {}", entry.file, file_errors.join("; ")));
        }
    }

    if catalog_path.exists() {
        match fs::read_to_string(&catalog_path) {
            Ok(actual) => {
                let expected = serialize_catalog_from_agents(&entries);
                if actual != expected {
                    errors.push(
                        "catalog.json is out of date — run \"cargo run -- build-catalog\""
                            .to_string(),
                    );
                }
            }
            Err(err) => errors.push(format!("failed to read catalog.json: {err}")),
        }
    } else {
        errors.push("catalog.json is missing — run \"cargo run -- build-catalog\"".to_string());
    }

    if errors.is_empty() {
        Ok(entries.len())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_slug_format() {
        assert!(is_valid_slug("trade-pre-clearance"));
        assert!(is_valid_slug("rule-206-4-5"));
        assert!(!is_valid_slug(""));
        assert!(!is_valid_slug("Trade-Pre-Clearance"));
        assert!(!is_valid_slug("-leading"));
        assert!(!is_valid_slug("trailing-"));
        assert!(!is_valid_slug("double--dash"));
    }

    #[test]
    fn validates_date_format() {
        assert!(is_valid_date("2026-12-09"));
        assert!(!is_valid_date("2026-12-9"));
        assert!(!is_valid_date("2026/12/09"));
    }

    #[test]
    fn detects_cadence_lead_boilerplate() {
        assert!(has_cadence_lead("Daily agent that checks emails."));
        assert!(has_cadence_lead(
            "Monthly or quarterly agent: builds packs."
        ));
        assert!(has_cadence_lead("Real-time agent for alerts."));
        assert!(!has_cadence_lead("Daily checks for emails."));
        assert!(!has_cadence_lead("Checks archived emails daily."));
        assert!(!has_cadence_lead("Daily agents should not match."));
    }

    #[test]
    fn detects_tool_mentions_and_word_boundaries() {
        assert!(mentions_upload_or_mcp(
            "Please upload files before running."
        ));
        assert!(mentions_upload_or_mcp("Upload file or connect MCP."));
        assert!(!mentions_upload_or_mcp("Reviews compliance records."));
        assert!(contains_word_ci("Uses Greenboard data.", "greenboard"));
        assert!(!contains_word_ci("Uses greenboards data.", "greenboard"));
    }
}
