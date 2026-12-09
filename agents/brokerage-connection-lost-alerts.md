---
title: Brokerage connection lost alerts
slug: brokerage-connection-lost-alerts
category: Trade Compliance
summary: "Checks employee brokerage account feeds for disconnected, errored, expired-credential, or stale connections with no sync in more than 7 days relative to Rule 204A-1 reporting deadlines. Groups broken accounts by employee and drafts consolidated relink instructions or account-closure checks for approval."
inputs:
  - "Daily brokerage feed health export (employee name/email, custodian/brokerage name, masked account ID, connection status, last successful sync date, error reason)"
  - Your firm’s Code of Ethics brokerage-monitoring policy (grace period before manual statements are required)
outputs:
  - "A daily prioritized list of disconnected, expired, or stale brokerage feeds grouped by days since last sync"
  - Drafted employee outreach emails with tailored relink steps and fallback manual-statement deadlines
  - Compliance escalation flags for accounts disconnected past policy grace periods
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [personal trading, brokerage feeds, Rule 204A-1, FINRA 3210, employees]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Monitoring and draft notifications only. Compliance must approve escalating delinquent feeds or requesting manual statements.
---

## What it does

Automated personal trading surveillance fails silently when an employee changes their brokerage password, turns on new MFA, or switches custodians—leaving the firm blind to trades in that account for weeks.

Every business day, this agent checks brokerage feed statuses for broken OAuth/aggregator tokens and stale sync dates, prioritizes accounts approaching quarterly reporting deadlines, and drafts clear, helpful relink emails for each affected employee (copying compliance).

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export daily brokerage connection statuses including last successful sync timestamp and error code/type (e.g., MFA required, invalid credentials, closed account).
- Confirm your policy grace period (e.g., relink within 5 business days or upload manual PDF statements).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the brokerage connection status export and policy thresholds are loaded.
2. Flags connections marked Disconnected, Error, Credentials Expired, or Stale (no sync beyond expected cadence).
3. Calculates days since last successful sync and checks proximity to quarter-end Rule 204A-1 transaction reporting deadlines.
4. Groups accounts by employee so an employee with multiple broken accounts receives one consolidated message.
5. Drafts tailored relink instructions (with fallback check if the account was closed) for compliance approval.

## Prompt

```text
You are a personal trading compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Identify employee brokerage accounts with broken, disconnected, or stale data feeds and prepare employee relink notifications with compliance tracking.

Inputs I will provide:
- Daily brokerage connection status export (employee name/email, brokerage/custodian, masked account ID, connection status, error message/code, last sync timestamp, account status)
- Firm personal trading monitoring policy (stale-feed threshold in days, relink SLA, fallback manual statement rule)

If the connection status export is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not fabricate account statuses.

Review steps:
1. Identify all active covered accounts whose connection is in error/disconnected state or whose last successful sync exceeds the firm's stale threshold (default: >3 days for daily feeds).
2. Classify urgency: Escalation (>14 days disconnected or near quarter-end reporting deadline), Action Needed (4–14 days), or New Break (1–3 days).
3. Group broken accounts by employee and map error types to clear next steps (e.g., re-authenticate MFA, update password, confirm if account was closed/transferred).
4. Draft one consolidated, polite relink email per affected employee (CC compliance) stating the affected brokerage/masked account, relink deadline, and fallback instruction to upload a PDF statement if relinking fails.

Output format:
- Daily feed health summary: total connected accounts, healthy %, new breaks, overdue breaks
- Disconnected accounts table: Employee | Brokerage | Masked Account | Status / Error | Last Sync | Days Stale | Urgency
- Draft employee relink emails (one per affected employee)

Rules:
- Never expose full account numbers; use masked last-4 identifiers only.
- Cite exact sync timestamps and error codes from the export.
- Do not send emails automatically; present drafts for compliance review.
```

## FAQ

### What if an employee says they closed the disconnected brokerage account?

Have the employee provide the final closing statement showing a $0 balance before marking the account closed in your compliance register, so Rule 204A-1 / FINRA 3210 records remain complete.

### Why check stale sync dates in addition to explicit error statuses?

Some aggregator connections quietly stop returning new transactions without throwing an explicit error code; checking last-sync timestamps catches silent gaps.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
