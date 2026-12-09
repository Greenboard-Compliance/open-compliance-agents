---
title: Statement upload chaser
slug: statement-upload-chaser
category: Trade Compliance
summary: "Reconciles manually monitored employee brokerage accounts against uploaded statements for the most recent completed reporting period, verifying period accuracy and prior late history. Flags missing statements by urgency tier and drafts personalized employee reminders and manager escalations listing masked accounts."
inputs:
  - "Inventory of manually reported / non-automated employee brokerage accounts (employee, manager, custodian, masked account, reporting cadence)"
  - Statements uploaded or received for the target statement period
  - "Firm Rule 204A-1 / FINRA Rule 3210 statement due date (e.g., 15th or 30th day after period end)"
outputs:
  - A list of employees and accounts missing the current period’s brokerage statement
  - "Escalating reminder messages tailored to reminder tier (Initial, Nearing Deadline, Overdue / Manager CC)"
  - A compliance completion tracker showing submission rate across manual accounts
cadence: Monthly
integrations: [Upload files, Any MCP connector]
tags: [personal trading, Rule 204A-1, FINRA 3210, brokerage statements, chaser]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Tracking and draft reminders only. Compliance must review exceptions (such as dormant/zero-activity accounts or approved extensions) before escalating to managers.
---

## What it does

Even firms with automated brokerage feeds always have a tail of manual accounts—foreign brokers, 401(k) brokerage windows, private trusts, or legacy custodians—that rely on monthly or quarterly PDF statement uploads.

On the 15th of each month (or your chosen schedule), this agent reconciles every active manual account against received statements, identifies exactly who is missing which statement, and drafts escalating, personalized reminder tasks.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide the active list of manually tracked accounts (excluding closed accounts) and the list of statements uploaded for the target month/quarter.
- Confirm the deadline date and when manager escalation begins.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the manual account roster, uploaded statement log, and target statement period are loaded.
2. Reconciles each required account against uploaded statements for the exact period (verifying period match, not just any file upload).
3. Flags missing accounts and checks whether the employee had prior late submissions.
4. Assigns reminder tier (Friendly Nudge vs. Deadline Warning vs. Overdue Escalation with Manager CC).
5. Drafts ready-to-send reminders listing the exact masked account(s) and statement period needed.

## Prompt

```text
You are a personal trading compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Reconcile manually reported employee brokerage accounts against uploaded statements for the target period and draft escalating reminder messages for missing accounts.

Inputs I will provide:
- Active manual brokerage account roster (employee name/email, manager, brokerage, masked account ID, cadence Monthly/Quarterly, status)
- Received/uploaded statements for the target period (employee, masked account ID, statement period covered, upload date)
- Target period and firm submission deadline

If the manual account roster or uploaded statement log is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess uploads.

Review steps:
1. Filter the manual roster to accounts due for the target reporting period (monthly accounts every month; quarterly accounts at quarter-end).
2. Match each due account against the received statements log by masked account ID and statement period. Flag accounts with no upload or an upload for the wrong period.
3. Check prior delinquency history (if provided) and calculate days until due or days overdue.
4. Assign reminder tier: Tier 1 (Initial / Before Due Date), Tier 2 (Final Warning / Due Within 3 Days), or Tier 3 (Overdue — CC Manager / Compliance Escalation).
5. Draft one consolidated reminder per employee naming each missing brokerage, masked account ID, and exact statement period required.

Output format:
- Period completion scorecard: due accounts, received count, missing count, completion %
- Missing statement table: Employee | Manager | Brokerage | Masked Account | Missing Period | Days Overdue/Remaining | Tier
- Draft employee reminder emails / tasks

Rules:
- Mask account numbers (last 4 digits only) and cite exact period dates.
- Do not send reminders or waive statement requirements on your own; present drafts for compliance review.
```

## FAQ

### Under Rule 204A-1, how soon after quarter-end are quarterly transaction reports due?

SEC Rule 204A-1 requires access persons to submit quarterly transaction reports no later than 30 days after the end of each calendar quarter.

### How should the agent handle an account with zero trades during the month?

Unless your Code of Ethics permits a "no-activity" attestation in lieu of a statement, the account remains due for its periodic statement so holdings and confirmations stay verifiable.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
