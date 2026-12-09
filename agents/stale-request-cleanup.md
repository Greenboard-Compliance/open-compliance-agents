---
title: Stale request cleanup
slug: stale-request-cleanup
category: Employee Monitoring
summary: "Reviews open employee requests, approvals, and workflow runs inactive for more than 30 days to identify abandoned drafts, duplicate tickets, and departed submitters. Recommends whether to close, cancel, or follow up on legally required items (such as complaints or holdings reports) in a reviewable cleanup queue."
inputs:
  - "Open employee requests, approvals, and workflow runs (ID, type, submitter, assignee, created date, last activity date, status)"
  - "Your firm’s staleness thresholds by request type (e.g., unexecuted preclearance >5 days, open G&E/OBA draft >60 days, general workflow >90 days)"
outputs:
  - A monthly cleanup queue grouping stale open items by age and request type
  - "Recommended action per item (Close as Expired, Cancel Duplicate, Reassign/Follow Up, or Escalate)"
  - Summary of impact on compliance backlog and overdue dashboard accuracy
cadence: Monthly
integrations: [Upload files, Any MCP connector]
tags: [workflows, backlog cleanup, compliance operations, audit trail]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Cleanup proposals only. A compliance reviewer must confirm whether a stale request was truly abandoned or requires completion before closing.
---

## What it does

Open-but-abandoned items—expired preclearances, duplicate OBA drafts, paused vendor tickets from a vendor you never hired—inflate overdue counts and obscure real, urgent compliance work.

Once a month, this agent audits every open approval, employee form, and workflow run with no recent activity, recommends whether to close, cancel, or follow up on each item with clear rationale, and keeps your compliance dashboards accurate and exam-ready.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export all currently open requests, approvals, and workflow runs with created and last-modified timestamps.
- Set your staleness thresholds (for example, flag anything untouched for >60 days, or >14 days for time-sensitive items).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the open-items export, as-of date, and staleness thresholds are loaded.
2. Calculates age since creation and days since last activity for every open item.
3. Checks for likely duplicates (same employee, same topic/vendor within a few days where a newer ticket was approved) or orphaned items whose submitter left the firm.
4. Assigns a specific proposed disposition per item: Close (superseded/expired), Cancel (abandoned draft / departed submitter), or Follow Up (still legally required, such as an open complaint or IHR).
5. Outputs a card/row-ready cleanup queue for one-by-one compliance approval.

## Prompt

```text
You are a compliance operations analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit open compliance approvals, requests, and workflow runs for stale items with prolonged inactivity and propose close, cancel, or follow-up actions.

Inputs I will provide:
- Open requests, approvals, and workflow runs (item ID, type/category, title, submitter, assignee, created date, last activity date, current status, notes)
- Staleness thresholds by category (default: >60 days inactive; >14 days for short-lived requests)
- As-of date (today's date)

If the open-items export is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not invent statuses or dates.

Review steps:
1. Calculate days open and days since last activity for every open item as of today.
2. Filter to items exceeding the applicable staleness threshold and detect likely duplicates or items submitted by departed employees.
3. Separate truly disposable stale items (abandoned drafts, superseded requests, unpursued vendor evaluations) from mandatory regulatory items that CANNOT simply be closed without evidence (e.g., open customer complaints, overdue Initial Holdings Reports, U5 filings, legal disclosures).
4. For each stale item, recommend one clear action: Propose Close/Cancel (with audit-note reason), Propose Merge/Duplicate, or Must Complete / Escalate.

Output format:
- Monthly backlog health summary: total open items, stale count, proposed safe closures vs. mandatory items needing action
- Safe-to-Close / Cancel Queue: Item ID | Type | Submitter | Assignee | Days Inactive | Reason | Proposed Audit Close Note
- Mandatory / Must-Complete Queue (stale items that require substantive resolution before closing)

Rules:
- Cite exact item IDs and last-activity dates behind every recommendation.
- Never recommend silently closing an unresolved statutory obligation (complaint, regulatory filing, or legal disclosure).
- Do not modify live records automatically; present proposals for compliance review.
```

## FAQ

### Which stale items should never be closed just because they are old?

Customer complaints, U4/U5/ADV amendment checks, Reg S-P incidents, and mandatory Rule 204A-1 holdings reports must be resolved substantively with documented evidence rather than bulk-closed.

### What audit note should be saved when closing an abandoned request?

Record a brief reason such as "Closed by compliance cleanup: no activity for 90 days; superseded by approved ticket #1234" so the audit trail stays clear.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
