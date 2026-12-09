---
title: Attestation chaser
slug: attestation-chaser
category: Employee Monitoring
summary: "Checks active compliance attestation campaigns against employee completion statuses and due dates, excluding documented leave or terminated users. Flags pending employees within 7 days of the deadline or overdue, groups them by manager, and drafts tiered employee reminders and manager escalation summaries."
inputs:
  - "Active attestation campaign roster (who must attest to what, manager, role, due date)"
  - Current completion statuses (completed vs. pending/in-progress)
  - "Escalation schedule (e.g., 14 days out friendly nudge, 3 days out urgent warning, past due manager CC)"
outputs:
  - A list of employees with outstanding attestations grouped by manager and urgency tier
  - Tailored reminder messages escalating in firmness as the deadline nears
  - "Current completion % progress snapshot for compliance standups"
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [attestations, Code of Ethics, Rule 204A-1, chaser, employee compliance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Tracking and draft reminders only. A compliance reviewer must approve sending reminder batches or escalating to managers.
---

## What it does

Quarterly Code of Ethics transaction reports and annual compliance certifications routinely stall at 70% completion until the compliance team spends hours chasing stragglers manually.

Each week while a campaign is open, this agent reconciles who still owes an attestation against the due date, skips employees on approved leave, groups delinquents by manager, and drafts appropriately toned reminders—polite early nudges, firm 72-hour warnings, and overdue manager-CC escalations.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the live attestation campaign list showing pending vs. completed users and manager relationships.
- Provide today’s date and confirm when manager CCs should begin.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the campaign roster, due date, and current completion status are loaded.
2. Filters out completed users and documented LOA/terminated accounts.
3. Calculates days remaining until due date (or days overdue) and assigns a reminder tier.
4. Groups outstanding employees by manager so managers receive one clean summary rather than five separate emails.
5. Drafts personalized employee reminders and manager-escalation digests ready for approval.

## Prompt

```text
You are an employee compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Track outstanding quarterly or annual compliance attestations and draft escalating reminder messages for employees and managers.

Inputs I will provide:
- Attestation campaign roster (employee name, email, manager, attestation title, due date, status)
- Escalation cadence rules (days out for Tier 1 nudge, Tier 2 urgent warning, Tier 3 overdue manager CC)
- As-of date (today's date) and any leave/termination exclusions

If the campaign roster or due dates are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess completion statuses.

Review steps:
1. Calculate completion progress: total assigned (excluding documented LOA/departed), completed (# and %), remaining (# and %).
2. For each outstanding employee, compute days until due date (or days overdue) and assign Reminder Tier:
   - Tier 1 (>7 days remaining): Friendly reminder with link/steps
   - Tier 2 (1–7 days remaining): Urgent deadline reminder noting Code of Ethics requirement
   - Tier 3 (Overdue): Firm escalation notice copying manager
3. Group Tier 3 (and optionally Tier 2) lists by manager so compliance can send one clean manager summary.
4. Draft individualized employee messages (combining multiple open attestations for the same person into one message) plus manager escalation summaries.

Output format:
- Campaign Progress Snapshot (% complete, days remaining/overdue)
- Outstanding Employees Table (grouped by Manager/Tier)
- Draft Employee Reminder Messages (by Tier)
- Draft Manager Escalation Summaries

Rules:
- Cite exact attestation names and due dates in every draft message.
- Never send messages automatically; present all drafts for compliance approval.
```

## FAQ

### How does this differ from the Late quarterly attestation report?

Attestation chaser runs weekly while the campaign is active to drive 100% on-time completion; the Late quarterly attestation report runs right after the deadline closes to create the formal books-and-records audit log.

### Can this combine multiple overdue attestations into one reminder per person?

Yes—if an employee owes both an annual Code of Ethics certification and a quarterly transaction attestation, the agent consolidates both into one clear message.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
