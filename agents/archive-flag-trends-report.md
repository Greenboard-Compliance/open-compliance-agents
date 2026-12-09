---
title: Archive flag trends report
slug: archive-flag-trends-report
category: Recordkeeping
summary: "Aggregates communications surveillance flag volumes, escalation rates, and review turnaround times over the past 90 days across channels, rules, teams, and reviewers. Flags sudden volume drops indicating broken archive feeds, spike anomalies, and outlier reviewer clearance rates in an executive oversight memo."
inputs:
  - "Quarterly communications archive flag summary (counts by rule, channel, department/team, reviewer, and final outcome)"
  - Prior quarter’s trend report for quarter-over-quarter comparison (optional)
  - Firm supervision metrics or escalation thresholds
outputs:
  - "A quarterly surveillance trend memo comparing flag volume, escalation rates, and review timeliness across channels and teams"
  - "Identification of spikes, drops, or anomalous reviewer clearance patterns"
  - CCO sign-off summary formatted for the annual compliance review file
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [communications surveillance, CCO report, annual review, FINRA 3110, SEC Rule 206(4)-7]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Analytical reporting only. The CCO or supervising principal must review anomalies and sign off on supervisory conclusions.
---

## What it does

During SEC and FINRA exams, Chief Compliance Officers must show not only that communications are archived and reviewed, but that leadership monitors trends across email, text, chat, and social channels over time.

Each quarter, this agent compiles flag volumes, escalation outcomes, channel shifts, and reviewer consistency across your supervision program, compares against prior quarters, highlights unusual spikes or under-reporting channels, and delivers an exam-ready CCO trend memo.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export quarterly flag counts and disposition outcomes segmented by rule, communication channel, team, and reviewer.
- Include the previous quarter’s numbers if you want quarter-over-quarter variance analysis.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies quarterly flag and disposition datasets are present, asking for missing channel or reviewer breakdowns if needed.
2. Computes volume, escalation rate, and overdue/SLA metrics across channels (email, SMS, WhatsApp/chat, social, voice/meetings) and teams.
3. Compares quarter-over-quarter trends to spotlight sudden drops (which may indicate a broken archive feed) or spikes.
4. Checks reviewer variance to flag potential rubber-stamping (e.g., abnormally fast clearance or 0% escalation vs. peers).
5. Produces a formal quarterly CCO memo ready for the Rule 206(4)-7 / FINRA 3120 annual review.

## Prompt

```text
You are a compliance reporting analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Produce a quarterly communications surveillance trend report for the Chief Compliance Officer summarizing flag volume, channel coverage, team trends, and reviewer outcomes.

Inputs I will provide:
- Quarterly archive flag data (totals by rule/category, channel, team/branch, reviewer, disposition, review latency)
- Prior quarter baseline metrics (optional)
- Firm supervision SLA targets and archive feed inventory

If the quarterly flag data is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not invent figures.

Review steps:
1. Summarize overall surveillance activity: total messages archived (if provided), total flags generated, % reviewed on time, and escalation/coaching outcomes.
2. Break down trends by (a) communication channel (watching closely for unexpected drops that could signal a disconnected feed), (b) rule/risk category, and (c) business unit or branch.
3. Analyze reviewer consistency across supervising principals (volume handled, average review time, escalation rates) to detect bottlenecks or anomalous clearance patterns.
4. Highlight notable quarter-over-quarter shifts and any repeat offenders or emerging communication risks.
5. Draft recommended follow-up actions for the next quarter (lexicon tuning, targeted rep training, or feed health checks).

Output format:
- CCO Executive Summary (1-page narrative + KPI table)
- Channel & Category Trend Tables (with QoQ % change if baseline provided)
- Reviewer & Supervision SLA Summary
- Anomalies, Potential Feed Gaps & Next-Quarter Action Items

Rules:
- Cite exact dataset fields, numbers, and date ranges for every metric.
- Separate quantitative observations from supervisory interpretation.
- Present as a formal draft for CCO review and retention in the firm's annual review file.
```

## FAQ

### Why can a sudden drop in flags on a channel be a red flag?

A sharp drop in SMS, LinkedIn, or chat flags often means an archiving connector expired or broke rather than employees suddenly behaving better—monitoring volume trends catches silent ingestion gaps.

### How does this fit into FINRA Rule 3120 or SEC Rule 206(4)-7?

Quarterly trend memos provide documented evidence that supervisory controls are regularly tested, evaluated, and adjusted over the course of the year.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
