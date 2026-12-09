---
title: Policy review reminders
slug: policy-review-reminders
category: Policy Testing
summary: "Audits the firm’s policy register against each document’s last documented review date and required review cadence (default 12 months). Flags overdue policies, items coming due within 60 days, and unassigned or inactive policy owners, and drafts targeted owner reminder emails and review checklists."
inputs:
  - "Your policy and procedure register (policy title, section/owner, last reviewed date, approval date, review cadence)"
  - "Target review window (default: 12 months under SEC Rule 206(4)-7 / annual FINRA Rule 3120 cadence, plus 30/60-day upcoming warnings)"
outputs:
  - "A list of overdue policies (>12 months since last review) and policies coming due within 60 days"
  - Tailored review tasks and draft reminder messages for each policy owner
  - An annual policy-currency scorecard for the CCO
cadence: Monthly
integrations: [Upload files, Any MCP connector]
tags: [policy governance, annual review, SEC Rule 206(4)-7, FINRA 3110]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Tracking and draft reminders only. Policy owners and the CCO must conduct the substantive review and document sign-off.
---

## What it does

Large firms often split compliance documentation across standalone policies—Code of Ethics, Cybersecurity IRP, BCP, Valuation, Best Execution, Proxy Voting, Marketing, and AML—making it easy for individual documents to quietly pass their 12-month review anniversary.

This monthly agent audits every policy’s last-reviewed date, flags overdue and soon-to-be-due documents, checks for missing owners, and drafts tailored review tasks referencing any relevant regulatory changes from the past year.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your policy register with document names, assigned owners, and last review/adoption dates.
- Specify your lead-time warning window (e.g., flag anything due within 60 days).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the policy register and reference date are provided.
2. Calculates months/days elapsed since each policy’s last documented review and compares against its required cadence (default 12 months).
3. Buckets policies into Overdue, Due Within 30 Days, Due Within 60 Days, and Current.
4. Flags any policy missing an assigned owner or assigned to an inactive employee.
5. Drafts owner reminder emails and review checklists for compliance approval.

## Prompt

```text
You are a compliance governance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit the firm's compliance policy register to identify policies overdue or coming due for annual review and draft owner review reminders.

Inputs I will provide:
- Policy register (policy ID/name, version, owner, last reviewed date, review cadence, status)
- As-of date (today's date) and advance notice window (default: 60 days)

If the policy register or last-reviewed dates are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess dates.

Review steps:
1. Check every active policy against its required review cadence (default: 12 months) as of today's date.
2. Categorize each policy: Overdue (>12 months), Due Within 30 Days, Due in 31–60 Days, Missing Review Date, or Current.
3. Flag any policy lacking an active owner.
4. Draft a concise, actionable review reminder for each owner with Overdue or Due Within 60 Days policies, including a mini-checklist (confirm operational accuracy, check recent SEC/FINRA changes, update version/date, obtain CCO approval).
5. Summarize overall policy currency % for CCO tracking.

Output format:
- Monthly policy currency summary (% current, overdue count, due within 60 days, ownerless count)
- Action table: Policy Name | Owner | Last Reviewed | Next Due | Days Overdue / Remaining | Status
- Draft owner reminder emails / tasks

Rules:
- Cite exact policy names, versions, and dates from the register.
- Never alter review dates or send reminders without compliance officer approval.
```

## FAQ

### Do all compliance policies have to be reviewed on the exact same date?

No—many firms stagger policy reviews monthly across the year so the CCO is not reviewing every manual simultaneously, as long as each policy is reviewed at least annually.

### What should count as a completed review?

A documented review by the policy owner and CCO noting whether updates were needed or confirming no changes were required, with a new review date and approver recorded.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
