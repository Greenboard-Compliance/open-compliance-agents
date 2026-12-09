---
title: New hire 10-day holdings chaser
slug: new-hire-10-day-holdings-chaser
category: Trade Compliance
summary: "Tracks newly hired or designated access persons against the SEC Rule 204A-1 10-calendar-day deadline for Initial Holdings Reports and brokerage account connections. Buckets employees as due soon, urgent, or overdue, flags unlinked accounts, and drafts tailored reminders and overdue exception notes."
inputs:
  - "New hire / newly designated access-person roster (employee name, email, manager, hire/designation date, access-person flag)"
  - Initial Holdings Report (IHR) submissions and connected brokerage account statuses
  - Firm Code of Ethics onboarding rules (10-calendar-day Rule 204A-1 deadline and acceptable evidence)
outputs:
  - A prioritized tracker of new hires approaching or past the 10-day SEC Rule 204A-1 Initial Holdings Report deadline
  - "Exact days elapsed, statutory due date, and whether holdings data is current within 45 days"
  - Drafted reminder tasks for new hires and escalation alerts for compliance
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [new hires, Rule 204A-1, Initial Holdings Report, Code of Ethics, onboarding]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Tracking and draft reminders only. Compliance must verify submitted holdings completeness and document any statutory 10-day late exceptions.
---

## What it does

Under SEC Rule 204A-1(b)(1), every new "access person" must submit an Initial Holdings Report (IHR) within 10 days of becoming an access person—with holdings information current as of a date no more than 45 days prior. Missing the 10-day statutory window is one of the most common SEC exam deficiencies.

Every week, this agent checks every recently hired or newly promoted access person against their brokerage feed connections and IHR submissions, flags anyone approaching day 7–10 or already overdue, and drafts timely reminders plus manager/CCO escalations.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide your recent hire/access-person promotion roster with exact start/designation dates alongside IHR and brokerage connection records.
- Note whether the firm counts 10 calendar days strictly from hire date or access-person designation date.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the new-hire/access-person list and IHR/brokerage records are loaded.
2. Calculates the exact 10-calendar-day statutory due date and days remaining or overdue for each person.
3. Checks both whether an IHR (or "no holdings" attestation) was submitted AND whether disclosed brokerage accounts are linked/statement-uploaded.
4. Buckets employees into Due Soon (Days 1–7), Urgent (Days 8–10), Overdue (>10 days), and Complete.
5. Drafts personalized reminder messages (reminding employees of the 45-day currency rule) and compliance exception notes for any overdue cases.

## Prompt

```text
You are a Code of Ethics onboarding analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Track newly hired or newly designated access persons against the SEC Rule 204A-1 10-day Initial Holdings Report (IHR) deadline and draft follow-up reminders and compliance alerts.

Inputs I will provide:
- New hire / newly designated access-person roster (employee name, email, manager, hire/access-person effective date)
- Initial Holdings Report submissions (submission date, holdings as-of date, status) and connected brokerage account status
- As-of date (today's date) and firm onboarding policy

If the new-hire roster or IHR/brokerage records are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess dates.

Review steps:
1. For each access person hired or designated within the past 60 days without a completed IHR, compute: Due Date = Effective Date + 10 calendar days, and Days Remaining or Days Overdue as of today.
2. Verify whether holdings data submitted is current within 45 days prior to the person becoming an access person (flag if >45 days old).
3. Check whether any brokerage account was declared without a live connection or initial statement.
4. Categorize each incomplete person: Overdue (>10 days — Critical Compliance Exception), Urgent (Days 8–10), or Upcoming (Days 1–7).
5. Draft a clear, supportive reminder to each incomplete new hire (explaining what is still missing and how to certify "no reportable holdings" if applicable) and an escalation note to compliance/manager for anyone Urgent or Overdue.

Output format:
- Weekly IHR Compliance Summary: total new access persons tracked, on-time %, urgent count, overdue count
- Incomplete New Hire Table: Employee | Manager | Effective Date | 10-Day Due Date | Days Remaining/Overdue | IHR Status | Brokerage Status | Tier
- Draft new-hire reminders & overdue compliance escalation notes

Rules:
- Cite exact effective dates, statutory deadlines, and submission timestamps.
- Separate factual deadline math from compliance exception handling.
- Do not send emails or mark reports waived on your own; present all drafts for compliance sign-off.
```

## FAQ

### What if a new hire owns zero reportable securities?

They must still submit a signed Initial Holdings Report (or written "no reportable securities" attestation) within the 10-day window so the firm has affirmative books-and-records proof.

### Does simply connecting a brokerage feed satisfy Rule 204A-1 Initial Holdings?

Only if the firm confirms the connected feed captured all reportable accounts and holdings current within 45 days and the employee certifies completeness within 10 days—any unlinked account or late certification still counts as a gap.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
