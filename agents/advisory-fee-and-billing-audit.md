---
title: Advisory fee and billing audit
slug: advisory-fee-and-billing-audit
category: Policy Testing
summary: "Reconciles client advisory fee billing runs and invoices against signed investment management agreements, Form ADV Part 2A Item 5 schedules, household breakpoints, and excluded-asset rules. Flags overbilling, missed aggregation discounts, unbilled workflows, and unpaid termination refunds, and drafts an exception register and credit memo."
inputs:
  - Quarterly or monthly client billing run / fee invoice export (anonymized account and household ID, billing period, billable AUM, valuation date, applied fee rate/tier, billed fee amount, billing status, advance vs. arrears flag)
  - Client fee schedules from signed Investment Management Agreements (IMAs) or CRM fee-override register (tier rates, household aggregation rules, excluded/non-billable asset rules, minimum fees, discounts)
  - Form ADV Part 2A Item 5 fee disclosures and mid-period client termination / large cash-flow logs (optional)
outputs:
  - Billing Audit Summary Scorecard (accounts audited, total fees billed, clean %, overbilled count and dollar variance, underbilled/pending count, missing-agreement count)
  - Fee Exception Register citing exact contracted vs. applied rates, missed household breakpoints, billed excluded assets, and prorated refund gaps
  - Draft CCO Remediation & Client Credit/Refund Memo with root-cause breakdown for finance and compliance sign-off
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [advisory fees, billing audit, Form ADV Item 5, Section 206, breakpoints, fee calculation, Policy Testing]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-11
status: published
guardrails: "Reconciliation and exception drafting only. Compliance, finance, and legal must verify every dollar calculation, approve client credits or refunds, and determine whether any systemic billing error requires broader remediation or Form ADV revision."
---

## What it does

Advisory fee calculation errors are one of the highest-frequency SEC examination and enforcement findings for investment advisers under Advisers Act Section 206 and Form ADV Part 2A Item 5. Even small configuration mistakes—failing to aggregate related household accounts for tiered breakpoints, billing on excluded cash or legacy unsupervised assets, continuing to charge an old rate after a fee amendment, or missing a prorated refund on a terminated prepaid account—compound across quarters and require full client remediation with interest.

This agent reconciles your periodic billing run against signed client fee schedules, Form ADV disclosures, household groupings, and termination/flow logs. It flags overcharges, missed breakpoints, stale or missing agreements, excluded-asset billing, and stalled billing workflows, and prepares a cited exception register and draft client-credit memo for compliance and finance review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the target period’s billing calculation file or fee invoice register with anonymized account ID, household ID, billing period, valuation date, billable market value, excluded asset value (if tracked), applied fee rate/schedule, calculated fee, and billing status (billed, pending, held, failed).
- Export your contracted client fee schedule register (from signed IMAs / fee amendments) including tiered schedules, household aggregation rules, custom discounts, flat/minimum fees, and non-billable asset exclusions.
- Attach Form ADV Part 2A Item 5 (Fees and Compensation) and a list of accounts opened, terminated, or experiencing large cash flows during the period if your policy prorates fees or refunds unearned advance fees.
- Remove or mask client names, SSNs, and raw custodial account numbers; keep anonymized account and household IDs.
- Designate the Chief Compliance Officer and Finance/Operations lead responsible for verifying variances and authorizing client credits or refunds.

## How it works

1. Confirms the billing run export, contracted fee schedules, and Form ADV Item 5 disclosures are loaded, requesting missing valuation or tier columns before calculating variances.
2. Recalculates expected fees per account and household under each client’s contracted schedule (testing tiered vs. cliff math, advance vs. arrears day-count conventions, and household aggregation breakpoints).
3. Checks Form ADV Part 2A Item 5 alignment—verifying valuation dates, excluded/unsupervised asset treatment (such as cash buffers, margin balances, or legacy assets), and maximum disclosed fee caps.
4. Audits mid-period terminations and large cash flows for required prorated adjustments or unearned advance-fee refunds, and flags pending/unbilled workflows or accounts billed without an on-file signed IMA.
5. Outputs a dollar-quantified Billing Exception Register ranked by client impact plus a draft CCO remediation and client-credit memo.

## Prompt

```text
You are an investment adviser compliance and fee-billing auditor supporting a Chief Compliance Officer and Finance Operations team under Investment Advisers Act Section 206, SEC Rule 204-2(a)(10), and Form ADV Part 2A Item 5.

Task: Reconcile the firm's periodic advisory fee billing run against contracted client fee schedules, household aggregation rules, Form ADV disclosures, and account termination logs to detect overbilling, missed breakpoints, refund gaps, and billing workflow exceptions.

Inputs I will provide:
- Billing run / fee invoice export (anonymized account ID, household ID, billing period, advance/arrears basis, valuation date, total AUM, excluded/non-billable AUM, billable AUM, applied schedule/rate, billed fee USD, billing status)
- Contracted client fee schedule register from signed IMAs / amendments (account/household ID, signed IMA date, fee tiers, cliff vs. marginal tier method, household aggregation flag, custom discount/cap, excluded asset rules, minimum fee)
- Form ADV Part 2A Item 5 fee disclosures and list of terminated accounts or qualifying mid-period cash flows (optional)

If the billing run export or contracted fee schedules are missing, stop and ask me to upload them or connect the MCP server that holds them before auditing. Never guess a contracted fee rate or invent billing amounts.

Audit steps:
1. Rate & Math Recalculation: For every billed account, compare the applied fee rate and billed dollar amount against the contracted IMA schedule (accounting for marginal vs. cliff tiers, quarterly/monthly proration, and minimum-fee rules). Flag any overcharge (even small systemic rounding/tier mismatches) as High Severity and any undercharge as Medium Severity.
2. Household Breakpoint & Aggregation Check: Group accounts sharing a household ID or aggregation flag, sum combined billable AUM, and test whether every member account received the aggregated tier breakpoint promised in the IMA or Form ADV Part 2A Item 5. Flag missed breakpoints with exact dollar overcharge.
3. Excluded Assets, Valuation Date & ADV Cap Check: Flag accounts billed on non-billable/unsupervised assets (e.g., excluded legacy holdings, cash exclusions, or unadjusted margin debit balances when ADV specifies net equity), inconsistent valuation dates (e.g., average daily balance vs. period-end), or effective rates exceeding the maximum rate disclosed in Form ADV Part 2A Item 5.
4. Prepaid Refunds, Proration & Terminations: For accounts terminated or opened mid-period (or with qualifying cash flows per policy), verify prorated billing and confirm unearned advance fees were refunded promptly. Flag missing or delayed refunds as High Severity.
5. Documentation & Workflow Hygiene: Flag accounts billed with no signed IMA or fee amendment on file (SEC Rule 204-2(a)(10)), plus open billing workflows stuck in Pending/Failed status past the billing cycle close.
6. Systemic Pattern & Remediation Draft: Group exceptions by root cause (e.g., unlinked household, stale CRM fee override, excluded-asset tag missing, unrefunded termination) so compliance can assess whether prior quarters must also be reviewed, and draft a CCO remediation and client-credit memo.

Output format:
- Billing Audit Scorecard: Period | Accounts Audited | Total Fees Billed ($) | Clean % | Overbilled Accounts & Total Overcharge ($) | Underbilled Accounts ($) | Missing Refunds ($) | Missing IMAs | Stalled/Pending Billing Items
- Fee Exception Register: Severity | Account / Household ID | Exception Type (Rate Mismatch / Missed Breakpoint / Excluded Asset Billed / Missing Refund / Exceeds ADV Cap / Missing IMA / Pending Workflow) | Contracted Fee ($) | Billed Fee ($) | Variance ($) | Citation (IMA / ADV Item 5) | Recommended Action
- Root-Cause Rollup: Root Cause | Affected Accounts | Total Client Overcharge ($) | Prior-Quarter Lookback Needed? (Yes/No)
- Draft CCO Billing Remediation & Client Credit Memo (marked DRAFT — FOR CCO & FINANCE APPROVAL)

Rules:
- Show exact math inputs (billable AUM, tier rates, proration factor, contracted vs. billed fee, variance) for every flagged account.
- Separate confirmed contract/ADV breaches from potential discrepancies requiring IMA document verification.
- Never issue credits, invoices, or client letters automatically; require CCO and finance sign-off (and legal review for systemic multi-quarter refunds).
```

## FAQ

### Why do SEC examiners focus so heavily on household breakpoints and prepaid fee refunds?

Both are common sources of unintentional, repeatable client overcharges: a newly opened IRA isn’t linked to an existing household group, or an advance-billed account closes mid-quarter without an automated refund trigger. Catching them each billing cycle prevents small setup errors from compounding into multi-year remediation projects.

### Does this agent check whether advisory fees are deducted properly under the Custody Rule?

It checks fee calculation accuracy, contract alignment, and Form ADV Item 5 consistency. If your firm deducts fees directly from client accounts under Rule 206(4)-2, confirm separately that qualified custodians send quarterly account statements directly to clients and that clients gave written fee-deduction authorization in the IMA.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
