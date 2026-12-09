use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use crate::schema::{
    category_slug_by_label, load_agent_files, AgentFile, CATEGORY_DEFINITIONS, VALID_CADENCES,
};

const SCHEMA_VERSION: u32 = 1;
const DEFAULT_STATUS: &str = "published";
const SOURCE_URL_PREFIX: &str = "https://www.greenboard.com/agents/";

fn push_json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_json_string_array(out: &mut String, items: &[String], indent: usize) {
    if items.is_empty() {
        out.push_str("[]");
        return;
    }
    let item_indent = " ".repeat(indent + 2);
    let close_indent = " ".repeat(indent);
    out.push_str("[\n");
    for (idx, item) in items.iter().enumerate() {
        out.push_str(&item_indent);
        push_json_string(out, item);
        if idx + 1 < items.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str(&close_indent);
    out.push(']');
}

fn push_json_str_slice(out: &mut String, items: &[&str], indent: usize) {
    if items.is_empty() {
        out.push_str("[]");
        return;
    }
    let item_indent = " ".repeat(indent + 2);
    let close_indent = " ".repeat(indent);
    out.push_str("[\n");
    for (idx, item) in items.iter().enumerate() {
        out.push_str(&item_indent);
        push_json_string(out, item);
        if idx + 1 < items.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str(&close_indent);
    out.push(']');
}

fn push_string_field(out: &mut String, key: &str, value: &str, trailing_comma: bool) {
    out.push_str("      ");
    push_json_string(out, key);
    out.push_str(": ");
    push_json_string(out, value);
    if trailing_comma {
        out.push(',');
    }
    out.push('\n');
}

fn push_optional_string_field(
    out: &mut String,
    key: &str,
    value: Option<&str>,
    trailing_comma: bool,
) {
    out.push_str("      ");
    push_json_string(out, key);
    out.push_str(": ");
    match value {
        Some(v) => push_json_string(out, v),
        None => out.push_str("null"),
    }
    if trailing_comma {
        out.push(',');
    }
    out.push('\n');
}

fn push_list_field(out: &mut String, key: &str, items: &[String], trailing_comma: bool) {
    out.push_str("      ");
    push_json_string(out, key);
    out.push_str(": ");
    push_json_string_array(out, items, 6);
    if trailing_comma {
        out.push(',');
    }
    out.push('\n');
}

fn push_agent(out: &mut String, agent: &AgentFile) {
    let get_str = |key: &str| -> &str {
        agent
            .data
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
    };
    let get_list =
        |key: &str| -> &[String] { agent.data.get(key).and_then(|v| v.as_list()).unwrap_or(&[]) };

    let slug = get_str("slug");
    let title = get_str("title");
    let category = get_str("category");
    let category_slug = category_slug_by_label(category);
    let summary = get_str("summary");
    let cadence = get_str("cadence");
    let inputs = get_list("inputs");
    let outputs = get_list("outputs");
    let integrations = get_list("integrations");
    let tags = get_list("tags");
    let featured = agent.data.get("featured").is_some_and(|v| v.is_truthy());
    let version = get_str("version");
    let license = get_str("license");
    let updated = get_str("updated");
    let status = agent
        .data
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or(DEFAULT_STATUS);
    let guardrails = get_str("guardrails");
    let source_url = format!("{SOURCE_URL_PREFIX}{slug}");

    out.push_str("    {\n");
    push_string_field(out, "slug", slug, true);
    push_string_field(out, "title", title, true);
    push_string_field(out, "category", category, true);
    push_optional_string_field(out, "categorySlug", category_slug, true);
    push_string_field(out, "summary", summary, true);
    push_string_field(out, "cadence", cadence, true);
    push_list_field(out, "inputs", inputs, true);
    push_list_field(out, "outputs", outputs, true);
    push_list_field(out, "integrations", integrations, true);
    push_list_field(out, "tags", tags, true);
    let _ = writeln!(out, "      \"featured\": {featured},");
    push_string_field(out, "version", version, true);
    push_string_field(out, "license", license, true);
    push_string_field(out, "updated", updated, true);
    push_string_field(out, "status", status, true);
    push_string_field(out, "guardrails", guardrails, true);
    push_string_field(out, "sourceUrl", &source_url, true);
    push_string_field(out, "prompt", &agent.prompt, false);
    out.push_str("    }");
}

pub fn serialize_catalog_from_agents(agents: &[AgentFile]) -> String {
    let mut out = String::new();
    out.push_str("{\n");
    let _ = writeln!(out, "  \"schemaVersion\": {SCHEMA_VERSION},");
    let _ = writeln!(out, "  \"count\": {},", agents.len());

    out.push_str("  \"categories\": [\n");
    for (idx, cat) in CATEGORY_DEFINITIONS.iter().enumerate() {
        out.push_str("    {\n");
        out.push_str("      \"slug\": ");
        push_json_string(&mut out, cat.slug);
        out.push_str(",\n");
        out.push_str("      \"label\": ");
        push_json_string(&mut out, cat.label);
        out.push('\n');
        out.push_str("    }");
        if idx + 1 < CATEGORY_DEFINITIONS.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ],\n");

    out.push_str("  \"cadences\": ");
    push_json_str_slice(&mut out, VALID_CADENCES, 2);
    out.push_str(",\n");

    out.push_str("  \"agents\": ");
    if agents.is_empty() {
        out.push_str("[]\n");
    } else {
        out.push_str("[\n");
        for (idx, agent) in agents.iter().enumerate() {
            push_agent(&mut out, agent);
            if idx + 1 < agents.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("  ]\n");
    }
    out.push_str("}\n");
    out
}

pub fn serialize_catalog(agents_dir: &Path) -> io::Result<String> {
    let agents = load_agent_files(agents_dir)?;
    Ok(serialize_catalog_from_agents(&agents))
}

pub fn write_catalog(root: &Path) -> io::Result<()> {
    let agents_dir = root.join("agents");
    let catalog_path = root.join("catalog.json");
    let output = serialize_catalog(&agents_dir)?;
    fs::write(&catalog_path, output)?;
    println!("Wrote {}", catalog_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_json_strings_correctly() {
        let mut out = String::new();
        push_json_string(&mut out, "line1\n\"quoted\"\\slash\t\u{0007}");
        assert_eq!(out, "\"line1\\n\\\"quoted\\\"\\\\slash\\t\\u0007\"");
    }

    #[test]
    fn formats_empty_and_non_empty_arrays() {
        let mut empty = String::new();
        push_json_string_array(&mut empty, &[], 6);
        assert_eq!(empty, "[]");

        let mut filled = String::new();
        push_json_string_array(&mut filled, &["a".to_string(), "b".to_string()], 2);
        assert_eq!(filled, "[\n    \"a\",\n    \"b\"\n  ]");
    }
}
