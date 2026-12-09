---
title: Watched-user flag alerts
slug: watched-user-flag-alerts
category: Recordkeeping
summary: "Matches flagged communications against the roster of watched users under heightened supervision across sender, recipient, and CC/BCC fields. Flags hits overlapping each rep’s supervision triggers and packages an immediate escalation brief with quoted excerpts, rule citations, and timestamped audit details."
inputs:
  - "Incoming flagged messages or archive alerts (message ID, timestamp, sender/recipient, rule triggered, excerpt)"
  - "Your firm’s watched-user list (heightened supervision reps, senior executives, departing employees, watchlist reviewers) and their assigned reviewers"
  - "Reason or focus areas for each watched user (e.g., complaints, off-channel, outside business, trading)"
outputs:
  - "Immediate, high-priority alert briefs for each watched user’s designated reviewer"
  - Context linking the flagged message to the user’s heightened supervision conditions
  - A timestamped supervision log entry documenting prompt review
cadence: Real time
integrations: [Upload files, Any MCP connector]
tags: [heightened supervision, communications surveillance, FINRA 3110, SEC, real time]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Alerting and triage only. The designated supervising principal must review the full message and document supervisory action.
---

## What it does

Representatives under heightened supervision, departing personnel, or employees on targeted watchlists require faster, more focused review than standard random sampling—especially under FINRA Rule 3110.

This agent filters incoming archive flags against your watched-user roster, correlates each hit with the specific heightened-supervision conditions or risks for that individual, and generates an immediate, concise alert brief for the assigned reviewer.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Maintain a current watched-user roster mapping each employee to their assigned reviewer and the specific risk areas being monitored.
- Connect or supply incoming archive flag events as they occur.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies both incoming flagged message events and the watched-user roster are loaded.
2. Matches sender, recipient, or CC/BCC participants against the watched-user list.
3. Checks whether the triggered flag overlaps with that individual’s heightened-supervision triggers (e.g., undisclosed OBA, performance claims, client complaints).
4. Packages an immediate alert brief containing the quoted message, rule triggered, supervision focus, and direct record reference.
5. Logs the alert timestamp to evidence timely escalation.

## Prompt

```text
You are a communications surveillance analyst supporting heightened supervision at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Screen flagged communications against the firm's watched-user roster and prepare immediate, targeted alerts for designated supervising reviewers.

Inputs I will provide:
- Incoming flagged communication events (message ID, timestamp, channel, sender, recipients, rule triggered, full message or excerpt)
- Watched-user roster (employee name/email, watch reason or heightened supervision terms, assigned reviewer, escalation priority)

If either the flagged events or the watched-user roster is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess watched-user identities.

Review steps:
1. Match all message participants (sender, recipients, CC/BCC) against the watched-user roster.
2. For each match, retrieve the employee's watch category (e.g., heightened supervision, notice/resignation period, prior disciplinary history, executive watch) and designated reviewer.
3. Evaluate how strongly the message content relates to the employee's specific watch conditions (Critical if directly implicated, Standard if routine flag).
4. Draft an immediate alert brief addressed to the designated reviewer summarizing the trigger, key excerpt, watch context, and recommended review deadline.
5. Prepare a supervision evidence row recording alert generation timestamp and message ID.

Output format:
- Immediate alert brief per matched event (To Reviewer | Watched User | Watch Reason | Trigger Rule | Urgency | Message ID & Timestamp | Quoted Excerpt | Suggested Next Step)
- Supervision audit log table

Rules:
- Cite exact message IDs, participants, timestamps, and verbatim quotes.
- Never alter heightened supervision status or contact the watched employee directly; route alerts solely to the assigned reviewer.
```

## FAQ

### Who typically belongs on a watched-user list?

Common entries include reps placed on heightened supervision under FINRA Rule 3110, employees with prior customer complaints or off-channel warnings, departing reps during notice periods, and employees under internal inquiry.

### Why separate watched-user alerts from the general archive queue?

Dedicated routing ensures high-risk flags do not sit in a multi-day general review backlog and creates an audit trail proving heightened supervision terms were actively enforced.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
