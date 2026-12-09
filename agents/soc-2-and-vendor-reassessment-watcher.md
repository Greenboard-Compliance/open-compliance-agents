---
title: SOC 2 and vendor reassessment watcher
slug: soc-2-and-vendor-reassessment-watcher
category: Vendor Risk
summary: "Audits the vendor inventory for expiring SOC 2 or ISO 27001 coverage periods, upcoming or overdue annual reassessments, and missing or deactivated internal owners. Drafts renewal tasks and vendor outreach messages requesting updated audit reports and bridge letters for compliance approval."
inputs:
  - "Your vendor inventory with criticality tiers, internal owners, last review dates, and next review due dates"
  - "SOC 2 Type II / ISO 27001 / penetration test metadata (report period end date, issuance date, bridge letter status)"
  - "Your firm’s reassessment cadence policy by risk tier (e.g., annual for Critical, biennial for Medium)"
outputs:
  - "A prioritized list of vendors with expired or expiring SOC 2/ISO reports (within 30/60/90 days), overdue reviews, or missing owners"
  - Drafted vendor outreach emails requesting updated SOC 2 reports and bridge letters
  - Suggested owner assignments and renewal tasks for compliance approval
cadence: Monthly
integrations: [Upload files, Any MCP connector]
tags: [vendor management, SOC 2, ISO 27001, annual review, third-party diligence]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Drafts only. A vendor owner or compliance reviewer must approve outreach emails and update official due dates or ownership records.
---

## What it does

Collecting a SOC 2 Type II report at onboarding is only half the requirement; regulators expect firms to review updated assurance reports annually and track bridge letters when reporting periods lag.

This monthly agent scans your vendor inventory against your reassessment policy, flags missing owners, overdue annual reviews, and SOC 2 or ISO certificates that have expired or expire within 90 days, and drafts vendor request emails and internal renewal tasks.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your vendor table including risk tier, owner, last review date, and current SOC 2 / ISO report coverage dates.
- State your firm’s reassessment rules (for example, Critical vendors reviewed every 12 months; bridge letter required if SOC 2 period ended >90 days ago).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Checks that the vendor export includes dates and tiers, asking for missing policy thresholds before running.
2. Calculates days remaining or days overdue for each vendor’s annual reassessment and SOC 2 / ISO 27001 coverage period.
3. Identifies vendors missing a designated internal owner or assigned to deactivated employees.
4. Drafts tailored renewal tasks and polite vendor request messages asking for updated SOC 2 reports, bridge letters, and subservice-organization updates.
5. Summarizes compliance readiness metrics for the monthly vendor risk log.

## Prompt

```text
You are a third-party risk compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit the firm's vendor management records to surface expiring or expired SOC 2 / ISO 27001 reports, overdue annual vendor reassessments, and vendors lacking an active internal owner.

Inputs I will provide:
- Vendor inventory export (vendor name, risk tier, status, internal owner, last reassessment date, next due date, SOC 2 / ISO report period end date, bridge letter date)
- Firm vendor reassessment policy (review cadence by tier, acceptable report age, bridge letter rules)
- Active employee roster (optional, to catch owners who left the firm)

If the vendor inventory or policy thresholds are missing, stop and ask me to upload them or connect the MCP server that holds them before proceeding. Do not guess dates or statuses.

Review steps:
1. Evaluate every active vendor against the firm's reassessment cadence and assurance-report freshness rules as of today's date.
2. Flag four exception buckets: (a) expired SOC 2 / ISO reports with no current bridge letter, (b) reports expiring within 30, 60, or 90 days, (c) overdue or unscheduled annual vendor reviews, and (d) active vendors with no owner or an inactive/departed owner.
3. Prioritize findings by vendor risk tier (Critical/High first) and days overdue.
4. For each vendor needing an updated SOC 2 / ISO report or bridge letter, draft a concise outreach email referencing the prior report period and requesting the current report plus any CUEC/exception updates.
5. Propose internal reassessment tasks and candidate replacement owners where an owner is missing.

Output format:
- Monthly status summary: total active vendors, % current, overdue count by tier, expiring within 90 days
- Prioritized exception table: Vendor | Tier | Owner | Issue Type | Report/Review Date | Days Overdue / Remaining | Recommended Action
- Draft vendor outreach emails (grouped by vendor)
- Ownerless vendor assignment queue

Rules:
- Cite the exact vendor record fields and dates behind every flag.
- Separate factual date calculations from suggested risk tier adjustments or owner recommendations.
- Do not send emails or modify vendor records automatically; present all drafts for compliance approval.
```

## FAQ

### When should a firm request a SOC 2 bridge letter?

If a critical vendor’s SOC 2 Type II audit period ended more than 90 days ago and the next annual report is not yet issued, requesting a signed bridge letter covering the gap period documents continuity of controls.

### Should low-risk vendors without client data access be held to the same SOC 2 rule?

Include your tier-specific documentation requirements in the policy input so the agent does not flag low-risk office or non-data vendors for missing SOC 2 reports.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
