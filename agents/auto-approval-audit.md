---
title: Auto-approval audit
slug: auto-approval-audit
category: Employee Monitoring
summary: "Audits employee disclosure submissions (OBAs, gifts and entertainment, private investments, political contributions) from the past 30 days that were auto-approved without human review. Flags high-risk auto-approvals, missing dollar amounts, or policy-threshold hits and queues items for compliance re-review."
inputs:
  - "Weekly log of approved employee disclosures and preclearances (submission ID, form type, employee, key values/amounts, approval mode Auto vs. Human Reviewer, approver, timestamp)"
  - "Form auto-approval rules/configuration settings (de minimis thresholds, rule conditions)"
  - "Firm compliance policy defining which categories strictly require human pre-approval (e.g., OBAs, private placements, political contributions)"
outputs:
  - A weekly re-review queue of all auto-approved submissions sorted by risk
  - Root-cause audit showing the exact form setting or rule condition that triggered each auto-approval
  - Recommended rule fixes where high-risk categories were auto-approved improperly
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [auto-approval, forms, OBAs, G&E, private investments, supervision]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Audit and re-review queuing only. Compliance must inspect flagged auto-approvals and update form approval settings where needed.
---

## What it does

Auto-approval rules are meant for low-risk hygiene—like a $15 coffee under G&E policy—but misconfigured rules can quietly auto-approve Outside Business Activities, private placements, or political contributions with zero compliance eyes on them.

Every week, this agent surfaces every employee disclosure approved automatically without a human reviewer, maps each one back to the exact form setting that allowed auto-approval, flags high-risk categories for immediate human re-review, and recommends tightening misconfigured thresholds.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the week’s form submissions showing approval method (auto-approved vs. human reviewer name) alongside your form auto-approval rules.
- Confirm which form types should NEVER auto-approve (for example, OBAs, private investments, legal disclosures, political contributions).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms both the submission approval log and form auto-approval settings are loaded.
2. Filters to all submissions approved automatically (or with system/blank human reviewer).
3. Flags high-risk auto-approvals (any OBA, private investment, political contribution, G&E near/above de minimis, or submissions with missing dollar amounts/free-text conflicts).
4. Traces each auto-approval back to the exact rule condition or threshold in the form configuration.
5. Outputs a prioritized human re-review list plus suggested setting changes.

## Prompt

```text
You are a compliance controls and supervision analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit employee form submissions that were auto-approved without human review, surface items needing retroactive compliance review, and pinpoint the form rules that permitted auto-approval.

Inputs I will provide:
- Form submission log (submission ID, form type such as OBA/G&E/Private Investment/Political Contribution/Personal Trade, employee, submitted fields/amounts, approval method Auto vs. Human, rule ID triggered, timestamp)
- Form auto-approval configuration / rule settings
- Firm policy on prohibited vs. permitted auto-approvals

If the submission approval log is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not invent rule settings.

Review steps:
1. Isolate all submissions approved without a human reviewer (Auto-Approved / System-Approved).
2. Classify each auto-approved item by risk:
   - CRITICAL: Any auto-approved OBA, Private Investment/Placement, Political Contribution, or Legal/Disciplinary disclosure (these normally require human review under SEC/FINRA rules).
   - HIGH: G&E or trade auto-approvals with missing/zero dollar values, vague counterparties, or values near policy caps.
   - LOW: Routine de minimis items explicitly permitted by written policy (e.g., <$25 coffee with documented rule match).
3. Map each auto-approved cluster back to the exact configuration rule or threshold that allowed it (e.g., "Auto-approve when amount is blank", "OBA rule set to auto-approve non-compensated roles").
4. Build a re-review queue for Critical/High items and draft recommended setting changes to close unintended auto-approval paths.

Output format:
- Weekly Auto-Approval Summary: total submissions, auto-approved count & %, Critical/High items needing re-review
- Re-Review Queue Table: Submission ID | Form Type | Employee | Key Values | Risk Tier | Auto-Approval Rule Triggered | Recommended Review Action
- Form Setting Remediation Proposals

Rules:
- Cite exact submission IDs and configuration rule names/thresholds.
- Never revoke employee approvals or alter form settings automatically; present findings for compliance admin approval.
```

## FAQ

### Why can "amount is blank" cause dangerous auto-approvals?

If a G&E rule checks "auto-approve if amount < $25" without requiring a numeric entry, a blank or text entry can sometimes evaluate as 0 and slip past human review.

### Should Outside Business Activities ever be auto-approved?

No—under FINRA Rule 3270 and RIA conflict-of-interest standards, firms must evaluate each OBA in writing to decide whether it interferes with client duties or must be restricted or disclosed.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
