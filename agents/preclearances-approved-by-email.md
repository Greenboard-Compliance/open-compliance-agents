---
title: Preclearances approved by email
slug: preclearances-approved-by-email
category: Trade Compliance
summary: Scans archived emails from the past 14 days for personal trade permissions requested or granted informally over email and reconciles them against formal preclearance requests within a three-business-day window. Flags unmatched email approvals and drafts pre-filled preclearance records with message citations.
inputs:
  - Daily archived emails between employees and compliance/supervisors mentioning personal trades or preclearance
  - Personal trade preclearance system records for the matching window
  - Your firm’s Code of Ethics personal trading preclearance policy
outputs:
  - A daily list of personal trade approvals given by email that lack a matching system preclearance record
  - "Pre-filled draft preclearance records (employee, security/ticker, side, quantity/dollar value, approver, approval timestamp, email ID)"
  - Policy reminder notes for approvals missing required Code of Ethics details
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [personal trading, preclearance, Code of Ethics, Rule 204A-1, email surveillance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Reconciliation and draft logging only. Compliance must confirm the approval scope and formally record or remediate the preclearance entry.
---

## What it does

When an advisor emails the CCO in a rush ("Can I buy 200 shares of AAPL today?") and gets a quick "Approved" reply, that informal approval often never makes it into the firm’s formal preclearance log—creating a gap during Rule 204A-1 personal trading reconciliations.

Every business day, this agent scans archived emails for ad-hoc trade approvals, checks whether a matching system preclearance record exists, extracts the trade and approver details, and prepares a draft preclearance entry for compliance to log.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide the day’s archived internal/compliance emails and your personal trade preclearance export.
- Confirm which approvers are authorized to grant Code of Ethics preclearances.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms archived emails and preclearance log exports are loaded.
2. Detects email threads requesting or granting permission to buy/sell a personal security ("preclear", "ok to trade", "approved to buy/sell", ticker + share count).
3. Extracts employee, ticker/CUSIP, trade direction, quantity/amount, approver name, and approval timestamp.
4. Reconciles each email approval against the preclearance system log within +/- 3 business days.
5. Flags unmatched email approvals and drafts pre-filled preclearance log records with exact email citations.

## Prompt

```text
You are a Code of Ethics and personal trading compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Detect personal trade preclearance approvals granted over email and reconcile them against the firm's formal preclearance system log.

Inputs I will provide:
- Archived emails involving employees, supervisors, or compliance (message ID, timestamp, sender, recipients, subject, body)
- Personal trade preclearance system records (request ID, employee, ticker/security, side, requested/approved dates, status)
- Firm Code of Ethics preclearance policy (authorized approvers, approval window, required trade fields)

If either the email archive or the preclearance log is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess trade details.

Review steps:
1. Identify email threads where an employee asks for permission to execute a personal securities transaction and/or a compliance officer/supervisor grants approval ("approved", "clear to trade", "go ahead", "looks good").
2. Extract key fields from the thread: employee, security/ticker, side (buy/sell/option), quantity or dollar amount, approver, approval timestamp, and whether restricted-list or blackout checks were mentioned.
3. Match each extracted email approval against the formal preclearance log by employee, security, and date (+/- 3 business days).
4. Flag all email approvals with no matching system record, plus any where an unauthorized approver responded or key fields (like ticker or side) were ambiguous.
5. Draft a pre-filled preclearance log entry for each unmatched approval and note any follow-up needed under Rule 204A-1.

Output format:
- Daily reconciliation summary: email approvals found, matched in system, unrecorded exceptions
- Unrecorded approval table: Date | Employee | Approver | Security | Side/Qty | Message ID | Gap / Risk Note
- Pre-filled draft preclearance entries for compliance confirmation

Rules:
- Cite exact message IDs, timestamps, and quoted approval lines.
- Separate extracted email facts from compliance remediation recommendations.
- Do not write entries to the live preclearance system automatically; present drafts for compliance sign-off.
```

## FAQ

### Why is logging ad-hoc email approvals important under SEC Rule 204A-1?

Examiners routinely compare executed employee brokerage trades against preclearance records; an email-only approval missing from the central log looks like an unapproved trade violation until manually hunted down.

### What if an email thread approved a trade vaguely without a share count or window?

The agent marks missing Code of Ethics fields explicitly so compliance can verify restricted-list status and clarify approval expiry before logging.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
