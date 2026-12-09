---
title: Onboarding completion alerts
slug: onboarding-completion-alerts
category: Employee Monitoring
summary: "Checks completed new-hire compliance onboarding checklists against role requirements and the 10-day Rule 204A-1 window across Code of Ethics, manual acknowledgments, holdings, OBAs, private investments, political contributions, and social accounts. Flags missing items or affirmative disclosures needing follow-up."
inputs:
  - "New-hire compliance onboarding completion event (employee name, role/department, start date, completion date, submitted items)"
  - "Firm compliance onboarding checklist (Initial Holdings Report / brokerage links, Code of Ethics ack, Compliance Manual ack, OBA/private-investment/political disclosure forms, social media registration)"
outputs:
  - "An immediate completion brief summarizing employee details, start date, completion date, and days-from-start timeliness"
  - "Item-by-item verification checking whether any required disclosures or attachments were skipped or triggered follow-ups (such as \"Yes\" legal/OBA answers)"
  - Drafted admin sign-off confirmation and link/checklist for closing onboarding
cadence: On event
integrations: [Upload files, Any MCP connector]
tags: [onboarding, new hires, Rule 204A-1, Code of Ethics, people and access]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Verification and alerting only. A compliance administrator must inspect any triggered disclosures (OBAs, outside accounts, legal \"Yes\" answers) before closing onboarding."
---

## What it does

When a new employee finishes their compliance onboarding packet, compliance still has to check three things before filing it away: did they beat the 10-day Rule 204A-1 clock, did every brokerage account actually link or upload a statement, and did any form disclose an OBA, gift, political contribution, or legal item requiring follow-up?

Triggered as soon as a new user completes their onboarding workflow, this agent audits every submitted item against your firm’s onboarding requirements and delivers a crisp sign-off alert to the compliance admin.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Supply the completed onboarding summary alongside your firm’s required checklist by role (access person vs. non-access person vs. registered rep).
- Include exact start/designation dates so 10-day timeliness is verified automatically.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the onboarding completion event and role-based onboarding checklist are loaded.
2. Calculates days from hire/access-person effective date to completion date (flagging if >10 calendar days under Rule 204A-1).
3. Checks completeness across Code of Ethics acknowledgment, Compliance Manual acknowledgment, Initial Holdings Report / brokerage accounts, OBA, private investments, political contributions, and social accounts.
4. Highlights any affirmative disclosures ("Yes" answers, disclosed OBAs, exempt account requests) requiring secondary compliance review.
5. Outputs a ready-to-file completion alert for admin sign-off.

## Prompt

```text
You are an employee compliance onboarding analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit a newly completed employee compliance onboarding submission for completeness, 10-day Rule 204A-1 timeliness, and triggered follow-up disclosures, and prepare an admin sign-off alert.

Inputs I will provide:
- New-hire onboarding completion record (employee name, email, manager, role/access-person flag, start/designation date, completion date, submitted forms & attachments)
- Firm role-based compliance onboarding checklist

If the completion record or submitted checklist items are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess missing items.

Review steps:
1. Check timeliness: calculate calendar days from start/access-person effective date to onboarding completion date (flag explicitly if Initial Holdings Report exceeded the 10-day Rule 204A-1 window).
2. Verify every required item for the employee's role was actually completed and signed (Code of Ethics, Compliance Manual, IHR / Brokerage Accounts, OBA disclosure, Private Investments, Political Contributions, Social Media accounts, Cybersecurity/Reg S-P training).
3. Screen submitted forms for secondary triggers: (a) disclosed OBAs or board seats, (b) private investments, (c) political contributions within pay-to-play lookback (2 years / 6 months), (d) legal/disciplinary "Yes" answers, or (e) accounts tagged exempt.
4. Recommend either Clean Sign-Off or Sign-Off With Secondary Review Tasks (listing each follow-up item).

Output format:
- Onboarding Completion Alert: Employee | Role | Start Date | Completion Date | Days Elapsed | Overall Status
- Checklist Verification Table (Required Item | Status | Notes / Triggers)
- Secondary Compliance Follow-Up Queue (if any disclosures triggered)

Rules:
- Cite exact submission dates and form responses.
- Never close onboarding or approve disclosed OBAs/exemptions automatically; route to the compliance admin for final sign-off.
```

## FAQ

### Why check political contributions during new-hire onboarding?

SEC Rule 206(4)-5 includes a two-year look-back (or six-month look-back for non-soliciting covered associates) on political contributions made BEFORE the employee joined the firm.

### What if an employee marks "N/A" for brokerage accounts?

Confirm they executed an explicit "no reportable accounts/holdings" certification dated within 10 days of becoming an access person.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
