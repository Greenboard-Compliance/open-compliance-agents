---
title: Website archive failure alerts
slug: website-archive-failure-alerts
category: Recordkeeping
summary: "Audits scheduled website archive capture logs for HTTP errors, DNS/TLS failures, timeouts, blank pages, bot-challenge interstitials, and sharp drops in captured content size. Prioritizes core marketing and campaign URLs, diagnoses likely root causes, and prepares a remediation queue and IT escalation notices."
inputs:
  - "Daily website capture job logs (monitored URL, capture timestamp, HTTP status, crawl status Success/Failed/Timeout, byte size / word count / screenshot indicator, error message)"
  - "Baseline page size / expected capture metrics from prior successful crawls (optional, to catch \"silent blank page\" 200 OK failures)"
  - Website archiving vendor SLA / retry escalation contacts
outputs:
  - "A daily alert report categorizing failed, timed-out, HTTP-blocked (403/429/WAF), and suspected blank/incomplete captures"
  - "Root-cause diagnosis per URL (WAF/Cloudflare block, JS-rendering timeout, redirect loop, 404 removed page)"
  - Prioritized retry checklist and vendor/IT escalation drafts for compliance operations
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [website archiving, archive health, SEC Rule 204-2, FINRA 4511, books and records]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Monitoring and triage only. Compliance or IT must verify whether a URL was intentionally retired (404) or blocked by a WAF/CDN, and trigger manual re-captures."
---

## What it does

Website archiving fails quietly all the time: a new Cloudflare WAF rule returns a 403 block or a "Checking your browser" challenge page with HTTP 200, or a heavy JavaScript page captures blank white screenshots—leaving your SEC Rule 204-2 / FINRA Rule 4511 books-and-records archive missing months of snapshots.

Every morning after nightly crawls finish, this agent checks capture statuses, HTTP codes, and dramatic byte-size or text-count drops against prior baselines, diagnoses likely technical causes, and flags every broken or blank capture for immediate retry.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export daily website capture job logs including HTTP status codes, error messages, captured word counts/byte sizes, and prior baseline sizes.
- Include the list of actively promoted landing pages and core firm domains so high-visibility URLs get prioritized first.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the nightly capture log is loaded, asking for missing error/size fields if needed.
2. Flags explicit failures (HTTP 4xx/5xx, DNS/TLS errors, crawler timeouts) AND silent failures (HTTP 200 with sharp >70% drop in word/byte count, or challenge-page strings like "Just a moment" / "Enable JavaScript").
3. Diagnoses likely root cause (CDN/WAF bot block, single-page-app render timeout, moved/retired URL, SSL issue).
4. Prioritizes core marketing domains and active campaign landing pages.
5. Outputs a concise alert brief with retry steps and IT/vendor escalation messages.

## Prompt

```text
You are an archiving and recordkeeping operations analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit daily scheduled website archive capture logs to detect failed, timed-out, blocked, or silently blank/incomplete captures and prepare a prioritized retry and escalation report.

Inputs I will provide:
- Nightly website archive capture log (site/URL, capture timestamp, crawl status, HTTP status code, error detail, captured text/word count or byte size, prior baseline size/text snippet)
- Critical URL priority list (optional)

If the website capture log is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not fabricate crawl errors.

Review steps:
1. Identify all explicit capture failures: status Failed/Error/Timeout, HTTP 4xx/5xx, SSL/DNS failures, or infinite redirect errors.
2. Screen "Successful" (HTTP 200) captures for silent incomplete/blank failures: sudden >70% drop in word count or byte size vs. prior baseline, or text snippets showing WAF/bot challenges ("Access Denied", "Just a moment...", "Please enable JavaScript", login walls).
3. Classify likely root cause per failed URL: (a) Bot/WAF block (needs crawler IP allowlist), (b) JS hydration timeout, (c) Retired/moved page (404/301 needing archive list update), or (d) Transient server timeout (safe to retry).
4. Prioritize Critical marketing/disclosure pages first and draft immediate retry actions plus IT/vendor escalation tickets.

Output format:
- Daily Archive Health Summary: total URLs scheduled, clean captures %, explicit failures, suspected blank/incomplete captures
- Failure & Anomaly Table: URL | Priority | Crawl Status / HTTP Code | Size vs. Baseline | Suspected Root Cause | Recommended Action (Retry / Allowlist / Retire URL)
- Draft IT / Archiving Vendor Escalation Note (grouped by root cause)

Rules:
- Cite exact URLs, timestamps, HTTP codes, and size comparisons from the log.
- Never delete a URL from archiving scope automatically—confirm with marketing/compliance before retiring a 404 URL.
```

## FAQ

### Why can an HTTP 200 "Success" status still mean a broken archive capture?

Bot-protection tools like Cloudflare or modern React/Next.js apps can return HTTP 200 with a captcha challenge or an empty loading spinner if the headless crawler times out—checking word count and byte-size drops catches these silent gaps.

### What should happen if a firm intentionally retires a landing page?

Confirm the final snapshot was preserved in your archive for the full SEC Rule 204-2 / FINRA Rule 4511 retention period (5–6+ years) before stopping future nightly crawls.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
