---
title: Unlogged customer complaints
slug: unlogged-customer-complaints
category: Recordkeeping
summary: "Scans archived inbound and outbound client emails and texts from the past 7 days for allegations of fee disputes, execution errors, misrepresentation, reimbursement demands, or legal threats, and reconciles hits against the complaint log. Flags unlogged potential complaints ranked by severity with draft log entries."
inputs:
  - "Daily archived client emails, texts, and chat messages"
  - Your firm’s current customer complaint log
  - Your firm’s written definition of a complaint (referencing FINRA Rule 4530 / 4513 and SEC books-and-records rules)
outputs:
  - A daily list of client messages that may constitute an unlogged written customer complaint
  - "Pre-filled draft complaint log entries (client name, rep, date received, channel, product/issue summary, rule trigger)"
  - "Escalation priority based on allegations (unauthorized trading, fee disputes, misrepresentation, service delay)"
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [communications surveillance, customer complaints, FINRA 4530, FINRA 4513, SEC]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Detection and draft logging only. A principal or compliance officer must determine whether a message meets the legal definition of a reportable complaint.
---

## What it does

Missing a written customer complaint buried in an advisor’s inbox or text thread is one of the fastest ways to trigger a FINRA Rule 4530 or SEC examination deficiency—especially when reps try to resolve client grievances informally without escalating.

Every business day, this agent reads client-facing emails and texts for explicit or subtle complaint language (allegations of unsuitable advice, missed trades, unexpected fees, unauthorized transactions, threats of arbitration or regulatory escalation), cross-checks your complaint log, and drafts a pre-filled log entry for compliance review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the day’s archived client communications and your current open/closed complaint log.
- Confirm firm policy on borderline service frustrations vs. reportable written grievances.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms both the archived communications batch and the current complaint log are loaded.
2. Screens messages for complaint indicators—fee/loss disputes, execution errors, miscommunication claims, demands for reimbursement, or legal/regulatory threats—while filtering out routine scheduling or benign market grumbling.
3. Cross-checks potential hits against the complaint log by client, rep, date, and topic to exclude items already logged.
4. Scores severity based on allegation type (sales-practice/fraud allegations highest, operational service issues medium).
5. Outputs a daily review list with quoted excerpts and pre-filled draft complaint log records.

## Prompt

```text
You are a communications surveillance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Review archived client communications to detect potential written customer complaints and verify whether each has already been recorded in the firm's complaint log.

Inputs I will provide:
- Archived client emails, SMS/texts, or chat messages for the review period
- Current firm customer complaint log
- Firm complaint policy / FINRA Rule 4530 & 4513 criteria (optional)

If either the communications data or the complaint log is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not guess.

Review steps:
1. Scan client-to-firm and rep-to-client messages for written expressions of grievance involving: (a) investment performance/losses tied to advisor conduct, (b) unauthorized trading or missed instructions, (c) unexpected fees, commissions, or billing errors, (d) misrepresentation or unsuitability, (e) demands for compensation/reimbursement, or (f) threats to involve attorneys, FINRA, or the SEC.
2. Distinguish genuine potential complaints from routine operational requests (e.g., password resets, normal document requests) or general macro market commentary.
3. Cross-check each candidate against the existing complaint log by client name, rep, date, and subject to identify unlogged items.
4. Classify unlogged candidates by urgency (Critical: regulatory threat, fraud/unauthorized trade, reimbursement demand; High: fee/loss dispute or execution error; Medium: service escalation needing review).
5. Draft a pre-filled complaint log entry for each unlogged candidate.

Output format:
- Daily surveillance summary: messages reviewed, candidates detected, already logged vs. unlogged
- Unlogged complaint queue: Date | Client | Rep | Channel | Message ID | Urgency | Quoted Trigger Excerpt | Cross-Check Result
- Pre-filled draft complaint log entries for compliance sign-off

Rules:
- Cite exact message IDs, timestamps, participants, and verbatim quotes for every finding.
- Separate quoted client statements from your regulatory classification.
- Never determine FINRA Rule 4530 reportability or message the client/rep on your own; escalate every candidate to a supervising principal.
```

## FAQ

### What counts as a written customer complaint under FINRA rules?

Under FINRA Rule 4513 and Rule 4530, any written statement (including email or text) by a customer or person acting on their behalf alleging a grievance involving firm or associated-person activities—not just formal letters—can trigger recordkeeping and reporting duties.

### What if a client sends a mild frustration that might just be a service issue?

The agent surfaces borderline items at Medium priority with the exact quote so a supervising principal can document why it was or was not logged.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
