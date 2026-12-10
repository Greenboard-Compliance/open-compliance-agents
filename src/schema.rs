use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

pub struct CategoryDefinition {
    pub slug: &'static str,
    pub label: &'static str,
}

pub const CATEGORY_DEFINITIONS: &[CategoryDefinition] = &[
    CategoryDefinition {
        slug: "employee_monitoring",
        label: "Employee Monitoring",
    },
    CategoryDefinition {
        slug: "trade_compliance",
        label: "Trade Compliance",
    },
    CategoryDefinition {
        slug: "marketing_review",
        label: "Marketing Review",
    },
    CategoryDefinition {
        slug: "regulatory_filings",
        label: "Regulatory Filings",
    },
    CategoryDefinition {
        slug: "recordkeeping",
        label: "Recordkeeping",
    },
    CategoryDefinition {
        slug: "policy_testing",
        label: "Policy Testing",
    },
    CategoryDefinition {
        slug: "vendor_risk",
        label: "Vendor Risk",
    },
];

pub const VALID_CADENCES: &[&str] = &[
    "Daily",
    "Weekly",
    "Monthly",
    "Monthly or quarterly",
    "Quarterly",
    "Annually",
    "On demand",
    "On request",
    "On event",
    "On submission",
    "On submission + weekly",
    "Per request",
    "Per vendor",
    "Real time",
];

pub const TITLE_MAX_LENGTH: usize = 60;
pub const SUMMARY_MIN_LENGTH: usize = 100;
pub const SUMMARY_MAX_LENGTH: usize = 450;

const FRONTMATTER_OPEN: &str = "---\n";
const FRONTMATTER_CLOSE: &str = "\n---";
const FENCE_PREFIX: &str = "```";
const BOM: char = '\u{feff}';

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontmatterValue {
    String(String),
    Bool(bool),
    List(Vec<String>),
}

impl FrontmatterValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[String]> {
        match self {
            Self::List(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            Self::String(s) => !s.is_empty(),
            Self::List(_) => true,
        }
    }
}

pub type FrontmatterMap = HashMap<String, FrontmatterValue>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub heading: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct AgentFile {
    pub file: String,
    pub raw: String,
    pub data: FrontmatterMap,
    pub body: String,
    pub prompt: String,
}

pub fn category_slug_by_label(label: &str) -> Option<&'static str> {
    CATEGORY_DEFINITIONS
        .iter()
        .find(|def| def.label == label)
        .map(|def| def.slug)
}

pub fn is_valid_category(label: &str) -> bool {
    category_slug_by_label(label).is_some()
}

pub fn is_valid_cadence(cadence: &str) -> bool {
    VALID_CADENCES.contains(&cadence)
}

fn unquote(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        return trimmed[1..trimmed.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\");
    }
    if trimmed.len() >= 2 && trimmed.starts_with('\'') && trimmed.ends_with('\'') {
        return trimmed[1..trimmed.len() - 1].replace("''", "'");
    }
    trimmed.to_string()
}

fn parse_list_item(line: &str) -> Option<&str> {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i == 0 || i >= bytes.len() || bytes[i] != b'-' {
        return None;
    }
    i += 1;
    let after_dash = i;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i == after_dash {
        return None;
    }
    Some(&line[i..])
}

fn is_valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn parse_key_value(line: &str) -> Option<(&str, Option<&str>)> {
    let colon = line.find(':')?;
    let key = &line[..colon];
    if !is_valid_key(key) {
        return None;
    }
    let rest = &line[colon + 1..];
    if rest.is_empty() {
        return Some((key, None));
    }
    let trimmed_start = rest.trim_start();
    if trimmed_start.len() == rest.len() {
        return None;
    }
    Some((key, Some(trimmed_start)))
}

pub fn parse_frontmatter(source: &str) -> (FrontmatterMap, String) {
    let text = source
        .strip_prefix(BOM)
        .unwrap_or(source)
        .replace("\r\n", "\n");
    let Some(after_open) = text.strip_prefix(FRONTMATTER_OPEN) else {
        return (HashMap::new(), text);
    };
    let Some(close_idx) = after_open.find(FRONTMATTER_CLOSE) else {
        return (HashMap::new(), text);
    };
    let after_close = &after_open[close_idx + FRONTMATTER_CLOSE.len()..];
    let body = if let Some(rest) = after_close.strip_prefix('\n') {
        rest.to_string()
    } else if after_close.is_empty() {
        String::new()
    } else {
        return (HashMap::new(), text);
    };

    let frontmatter_block = &after_open[..close_idx];
    let mut data: FrontmatterMap = HashMap::new();
    let mut list_key: Option<String> = None;

    for line in frontmatter_block.split('\n') {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(item) = parse_list_item(line) {
            if let Some(ref key) = list_key {
                if let Some(FrontmatterValue::List(items)) = data.get_mut(key) {
                    items.push(unquote(item));
                }
                continue;
            }
        }
        let Some((key, value)) = parse_key_value(line) else {
            continue;
        };
        let key_string = key.to_string();
        match value.map(str::trim).filter(|v| !v.is_empty()) {
            None => {
                data.insert(key_string.clone(), FrontmatterValue::List(Vec::new()));
                list_key = Some(key_string);
            }
            Some("true") => {
                data.insert(key_string, FrontmatterValue::Bool(true));
                list_key = None;
            }
            Some("false") => {
                data.insert(key_string, FrontmatterValue::Bool(false));
                list_key = None;
            }
            Some(trimmed_val) if trimmed_val.starts_with('[') && trimmed_val.ends_with(']') => {
                let inner = trimmed_val[1..trimmed_val.len() - 1].trim();
                let items = if inner.is_empty() {
                    Vec::new()
                } else {
                    inner
                        .split(',')
                        .map(unquote)
                        .filter(|s| !s.is_empty())
                        .collect()
                };
                data.insert(key_string, FrontmatterValue::List(items));
                list_key = None;
            }
            Some(trimmed_val) => {
                data.insert(key_string, FrontmatterValue::String(unquote(trimmed_val)));
                list_key = None;
            }
        }
    }

    (data, body)
}

pub fn split_sections(body: &str, level: usize) -> Vec<Section> {
    let marker = format!("{} ", "#".repeat(level));
    let mut sections = Vec::new();
    let mut current: Option<(String, Vec<&str>)> = None;
    let mut fenced = false;

    for line in body.split('\n') {
        if line.trim_start().starts_with(FENCE_PREFIX) {
            fenced = !fenced;
        }
        if !fenced {
            if let Some(heading) = line.strip_prefix(&marker) {
                if let Some((prev_heading, prev_lines)) = current.take() {
                    sections.push(Section {
                        heading: prev_heading,
                        content: prev_lines.join("\n").trim().to_string(),
                    });
                }
                current = Some((heading.trim().to_string(), Vec::new()));
                continue;
            }
        }
        if let Some((_, ref mut lines)) = current {
            lines.push(line);
        }
    }

    if let Some((heading, lines)) = current {
        sections.push(Section {
            heading,
            content: lines.join("\n").trim().to_string(),
        });
    }

    sections
}

pub fn extract_fenced_block(section_content: &str) -> Option<&str> {
    let mut offset = 0;
    while let Some(rel_start) = section_content[offset..].find(FENCE_PREFIX) {
        let start = offset + rel_start;
        let after_fence = &section_content[start + FENCE_PREFIX.len()..];
        let nl_pos = after_fence.find('\n')?;
        let lang = &after_fence[..nl_pos];
        let valid_lang = lang
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !valid_lang {
            offset = start + FENCE_PREFIX.len();
            continue;
        }
        let content_start = start + FENCE_PREFIX.len() + nl_pos + 1;
        let close_needle = format!("\n{FENCE_PREFIX}");
        let close_rel = section_content[content_start..].find(&close_needle)?;
        return Some(&section_content[content_start..content_start + close_rel]);
    }
    None
}

pub fn extract_prompt(body: &str) -> String {
    let sections: HashMap<String, String> = split_sections(body, 2)
        .into_iter()
        .map(|s| (s.heading.to_lowercase(), s.content))
        .collect();
    sections
        .get("prompt")
        .and_then(|content| extract_fenced_block(content))
        .map(|block| block.trim().to_string())
        .unwrap_or_default()
}

pub fn load_agent_files(agents_dir: &Path) -> io::Result<Vec<AgentFile>> {
    let mut filenames: Vec<String> = fs::read_dir(agents_dir)?
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.ends_with(".md").then_some(name)
        })
        .collect();
    filenames.sort();

    let mut agents = Vec::with_capacity(filenames.len());
    for file in filenames {
        let raw = fs::read_to_string(agents_dir.join(&file))?;
        let (data, body) = parse_frontmatter(&raw);
        let prompt = extract_prompt(&body);
        agents.push(AgentFile {
            file,
            raw,
            data,
            body,
            prompt,
        });
    }

    Ok(agents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_frontmatter_scalars_lists_and_booleans() {
        let doc = "\u{feff}---\r\ntitle: \"Sample \\\"Title\\\"\"\r\nslug: sample-slug\r\nfeatured: false\r\ntags: [alpha, \"beta\", 'gamma']\r\ninputs:\r\n  - First input\r\n  - \"Second input\"\r\n---\r\n\r\n## Prompt\r\n\r\n```text\r\nHello prompt\r\n```\r\n";
        let (data, body) = parse_frontmatter(doc);

        assert_eq!(
            data.get("title"),
            Some(&FrontmatterValue::String("Sample \"Title\"".to_string()))
        );
        assert_eq!(
            data.get("slug"),
            Some(&FrontmatterValue::String("sample-slug".to_string()))
        );
        assert_eq!(data.get("featured"), Some(&FrontmatterValue::Bool(false)));
        assert_eq!(
            data.get("tags"),
            Some(&FrontmatterValue::List(vec![
                "alpha".to_string(),
                "beta".to_string(),
                "gamma".to_string(),
            ]))
        );
        assert_eq!(
            data.get("inputs"),
            Some(&FrontmatterValue::List(vec![
                "First input".to_string(),
                "Second input".to_string(),
            ]))
        );
        assert_eq!(extract_prompt(&body), "Hello prompt");
    }

    #[test]
    fn split_sections_ignores_headings_inside_fenced_blocks() {
        let body = "## One\n\nText\n\n```\n## Not a section\n```\n\n## Two\n\nMore text\n";
        let sections = split_sections(body, 2);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].heading, "One");
        assert!(sections[0].content.contains("## Not a section"));
        assert_eq!(sections[1].heading, "Two");
        assert_eq!(sections[1].content, "More text");
    }
}
