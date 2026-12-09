---
title: Late quarterly attestation report
slug: late-quarterly-attestation-report
category: Employee Monitoring
summary: "Audits the most recently closed quarterly compliance attestation campaign against the assigned roster and documented leave or termination exceptions. Classifies every employee as on time, late with exact days overdue, or still missing, notes repeat late submitters from prior campaigns, and compiles manager escalations."
inputs:
  - "Quarterly attestation campaign roster (employee name, department/manager, access-person status, assigned attestation, due date)"
  - "Submission records (completion timestamp, status, approved extensions or leave-of-absence flags)"
  - Target due date (typically 30 days after quarter end per Rule 204A-1)
outputs:
  - "A formal post-deadline attestation compliance report detailing on-time, late (with exact days late), and still-missing employees"
  - Manager-grouped escalation list for still-missing employees
  - Audit-ready summary formatted for the firm’s books and records (SEC Rule 204-2 / 204A-1)
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [attestations, quarterly reporting, Rule 204A-1, Code of Ethics, books and records]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Audit reporting and escalation drafts only. Compliance must confirm approved PTO/leave extensions and document any disciplinary follow-up.
---

## What it does

Under SEC Rule 204A-1, quarterly transaction and Code of Ethics attestations are generally due within 30 days of quarter end (January 30/31, April 30, July 30/31, October 30/31). Tracking who finished before the deadline matters for reminders, but documenting who submitted late or remains missing the day after the deadline is critical exam evidence.

Running on the day after the quarterly due date, this agent audits the full campaign roster, computes exact days late for late submitters, flags remaining delinquents with manager details, excludes documented LOA/terminated exceptions transparently, and formats a clean compliance-file record.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the completed and outstanding campaign roster right after the quarterly deadline passes.
- Include any pre-approved extensions, leaves of absence, or terminated employees so exceptions are cleanly documented.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the attestation campaign roster, due date, and submission timestamps are loaded.
2. Classifies every assigned user: On Time (submitted <= due date), Late (submitted > due date, calculating exact days late), Still Missing (overdue), or Documented Exception (LOA/terminated before due date).
3. Calculates firmwide on-time %, total completion %, and repeat-late offenders if prior quarters are provided.
4. Groups still-missing employees by manager for immediate escalation.
5. Formats an exam-ready quarterly filing memo for the compliance records.

## Prompt

```text
You are a Code of Ethics compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Produce a post-deadline quarterly attestation compliance report documenting on-time, late, and still-missing submitters for the firm's books and records.

Inputs I will provide:
- Quarterly attestation campaign roster & submission log (employee, manager, role/access-person status, attestation name, due date, submission timestamp, status)
- Documented exceptions (terminated before due date, approved leave of absence, granted extensions)
- As-of date (day after due date or current review date)

If the campaign roster or due/submission dates are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess completion statuses.

Review steps:
1. Reconcile every person assigned the quarterly attestation against submission timestamps and documented exceptions.
2. Classify each person:
   - On Time: submitted on or before due date
   - Submitted Late: submitted after due date (calculate exact calendar days late)
   - Still Missing (Overdue): unsubmitted as of report date (calculate exact days overdue)
   - Exempt/Excluded: terminated prior to deadline or on documented LOA (list separately for audit completeness)
3. Compute summary KPIs: Total Required, On Time (# and %), Submitted Late (# and %), Still Missing (# and %).
4. Group Still Missing employees by Manager/Department and draft an urgent final-notice escalation for compliance approval.
5. Format the report with a Compliance Reviewer Sign-Off block for retention under Rule 204-2.

Output format:
- Quarterly Attestation Compliance File Header & KPI Scorecard
- Still-Missing (Overdue) Escalation Table: Employee | Manager | Role | Due Date | Days Overdue | Prior Late Flag
- Submitted Late Table: Employee | Due Date | Submitted Date | Days Late
- Documented Exceptions & On-Time Summary Appendix

Rules:
- Cite exact due dates and submission timestamps for every employee.
- Never alter submission statuses or send manager escalations automatically.
```

## FAQ

### Why keep a record of employees who submitted only 1 or 2 days late?

SEC examiners check whether access persons met the 30-day Rule 204A-1 deadline; logging late submissions—along with patterns of repeat lateness and documented reminders—shows active enforcement of your Code of Ethics.

### How should employees on medical or parental leave during the attestation window be documented?

List them in the Documented Exceptions appendix with leave dates and a post-return completion due date so your completion denominator stays auditable.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
