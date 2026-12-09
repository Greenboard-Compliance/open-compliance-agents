# Contributing to Open Compliance Agents

Contributions of new compliance agent prompts, regulatory refinements, and clearer output formats are welcome.

## File structure

Every agent lives at `agents/<slug>.md`, where `<slug>` is lowercase words joined by hyphens matching the frontmatter `slug`.

### Required frontmatter fields

- `title` — Plain-language name with no `"Agent"` suffix
- `slug` — Matches the filename (`<slug>.md`)
- `category` — One of the library's 17 compliance categories
- `summary` — 1–2 sentences describing what the agent does, for whom, and on what cadence
- `inputs` — Bullet list of what the user provides or connects
- `outputs` — Bullet list of what the agent produces
- `cadence` — e.g., `Daily`, `Weekly`, `Monthly`, `Quarterly`, `Annually`, `On event`, `On request`
- `integrations` — Inline list such as `[Upload files, Any MCP connector]`
- `tags` — Search terms (no commas inside individual tags)
- `version` — Semver (e.g., `1.0.0`)
- `license` — `MIT`
- `updated` — `YYYY-MM-DD`
- `status` — `published`
- `guardrails` — One sentence stating where a human compliance reviewer must decide

### Required body sections (in order)

1. `## What it does`
2. `## Before you start` (bullet list)
3. `## How it works` (numbered list)
4. `## Prompt` (a single fenced `text` code block holding the portable prompt)
5. `## FAQ` (`### Question?` headings followed by concise answers)

## Prompt standards

- **Portable & vendor-neutral inside `## Prompt`:** Do not hardcode proprietary table names, internal tools, or firm-specific secrets. Tell the assistant to ask the user to upload files or connect an MCP server if any required input is missing.
- **Human in the loop:** Every prompt must cite exact source documents/records, separate facts from judgment, and require human review before any filing, communication, or policy decision.
- **Plain language & rule citations:** Name relevant SEC or FINRA rules accurately (e.g., SEC Rule 206(4)-1, Rule 204A-1, Rule 206(4)-7, Rule 204-2, Reg S-P, FINRA Rules 2210, 3110, 3220, 3270, 4530).

## Validate locally

Before opening a pull request, run:

```bash
npm run validate
```
