---
title: Form 13F holdings check
slug: form-13f-holdings-check
category: Regulatory Filings
summary: "Reconciles quarter-end discretionary equity holdings against the official SEC List of Section 13(f) Securities by CUSIP and checks month-end totals against the $100 million filing threshold. Flags missed reportable positions, non-13(f) inclusions, de minimis omissions, and voting-authority gaps, and drafts an Information Table audit checklist."
inputs:
  - Quarter-end (and trailing calendar-year month-end) firm-wide discretionary account holdings with CUSIP, ticker, share quantity, market value, and account discretion/voting flags
  - Official SEC List of Section 13(f) Securities for the target quarter (by CUSIP)
  - Prior-quarter Form 13F-HR filing and Information Table (optional, for quarter-over-quarter variance review)
outputs:
  - Section 13(f) Filing Applicability & Deadline Memo ($100M month-end threshold check and 45-calendar-day due date)
  - Holdings Reconciliation Table (reportable 13(f) securities aggregated by CUSIP, non-13(f) exclusions, short/non-discretionary exclusions, and de minimis candidates)
  - Exception & Sign-Off Checklist flagging CUSIP mismatches, missing voting-authority allocations, shared-discretion managers, and large quarter-over-quarter swings
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [Form 13F, Section 13(f), Rule 13f-1, CUSIP, institutional investment manager, SEC filings, holdings]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-11
status: published
guardrails: "Reconciliation and filing-prep aid only. The Chief Compliance Officer, operations lead, or securities counsel must verify final share counts, market values, shared-discretion reporting, and EDGAR submission."
---

## What it does

Under Exchange Act Section 13(f) and SEC Rule 13f-1, an institutional investment manager that exercises investment discretion over $100 million or more in Section 13(f) securities on the last trading day of any month during a calendar year must file Form 13F-HR within 45 calendar days after quarter-end—and continue filing for the next three quarters. Common exam findings include crossing $100 million without noticing, reporting non-13(f) mutual funds or foreign ordinaries, forgetting to aggregate across custodians, or misclassifying shared discretion and voting authority.

This agent reconciles your quarter-end holdings against the official SEC List of Section 13(f) Securities by CUSIP, checks month-end discretionary totals against the $100 million threshold, isolates non-reportable and de minimis positions, and produces an exception list and pre-filing checklist ahead of the 45-day deadline.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export quarter-end holdings across all custodians and sub-advised sleeves with CUSIP, issuer name, security type (equity, ETF, convertible bond, call/put option), share/principal quantity, market value, investment discretion indicator, and proxy voting authority.
- Include trailing calendar-year month-end Section 13(f) totals if the firm is near the $100 million threshold or assessing initial/ongoing filing obligation.
- Download the official SEC Official List of Section 13(f) Securities for the specific calendar quarter being reviewed.
- Attach the prior quarter’s Form 13F-HR Information Table if available so large position jumps, drops, or missing recurring issuers are caught immediately.
- Remove or mask individual client names, SSNs, and raw account numbers; keep anonymized account IDs and discretion/voting flags.

## How it works

1. Confirms the reporting quarter, verifies all holdings files and the official SEC Section 13(f) list are loaded, and computes the exact 45-calendar-day EDGAR deadline (noting weekend/holiday rollover to the next business day).
2. Evaluates Section 13(f) filing applicability by checking month-end discretionary Section 13(f) totals against the $100 million threshold under Rule 13f-1(a).
3. Matches holdings by 9-character CUSIP against the official SEC 13(f) list, separating reportable long equity/ETF/option/convertible positions from excluded non-13(f) securities, short positions, and non-discretionary accounts.
4. Aggregates reportable holdings by CUSIP and option class (Put/Call), flags de minimis candidates (fewer than 10,000 shares AND less than $200,000 fair market value), and checks investment discretion (`SOLE`, `DFND`, `OTR`) and voting authority (`Sole`, `Shared`, `None`) totals.
5. Compares aggregated positions against the prior quarter’s filing (when provided) to flag unusual valuation/share discrepancies, unmapped CUSIPs, or corporate-action anomalies.
6. Outputs a structured reconciliation summary and CCO/operations pre-filing sign-off checklist.

## Prompt

```text
You are a senior regulatory filings analyst supporting an SEC-registered investment adviser or institutional investment manager preparing quarterly Form 13F-HR under Exchange Act Section 13(f) and SEC Rule 13f-1 (17 CFR 240.13f-1).

Task: Reconcile quarter-end holdings against the official SEC List of Section 13(f) Securities, verify $100 million filing applicability, flag data and classification exceptions, and prepare a pre-filing review checklist.

Inputs I will provide:
- Target calendar quarter-end date (e.g., Q4 YYYY)
- Firm-wide holdings export across custodians (anonymized account ID, discretion flag, proxy voting flag, CUSIP, ticker, issuer/class, security type, quantity, market value)
- Official SEC List of Section 13(f) Securities for that quarter
- Trailing calendar-year month-end 13(f) market values (optional, for threshold check)
- Prior quarter Form 13F-HR Information Table (optional, for variance check)

If the holdings export or official SEC 13(f) list is missing, stop and ask me to upload them or connect the MCP server that holds them before reconciling. Never guess whether a CUSIP is on the official SEC list or invent share counts or prices.

Review steps:
1. Applicability & Filing Clock: Calculate total discretionary Section 13(f) market value for the target quarter and check any provided month-end totals against the $100,000,000 threshold under Rule 13f-1(a) (noting that crossing $100M on any month-end triggers filing for that Q4 and the next three quarters). State the 45-calendar-day filing deadline after quarter-end (adjusting if it falls on a weekend or federal holiday).
2. Scope Exclusions: Separate and list excluded positions with clear reasons: (a) non-discretionary accounts, (b) short positions (do not net short positions against long positions in the same security), (c) securities not on the official SEC 13(f) list (e.g., open-end mutual funds, non-13(f) foreign ordinaries, fixed income outside listed convertibles), and (d) positions with missing or malformed 9-character CUSIPs needing manual lookup.
3. CUSIP Aggregation & Option Treatment: Aggregate reportable long positions by 9-character CUSIP (keeping Calls and Puts on separate rows from underlying shares and from each other). Verify fair market values are rounded to the nearest dollar (Form 13F XML reports exact dollars as of the January 2023 Form 13F amendments, not thousands).
4. De Minimis & Authority Checks: Flag positions eligible for the de minimis omission rule (fewer than 10,000 shares AND less than $200,000 aggregate fair market value across all discretionary accounts). Verify that Sole + Shared + None voting authority shares equal total reported shares for every row, and flag any sub-advised or shared-discretion rows (`DFND` / `OTR`) needing `OtherManager` coordination to avoid double-counting or omission.
5. Quarter-over-Quarter Variance Check (if prior filing provided): Highlight new positions, completely exited positions, and >25% share or valuation swings that could indicate unadjusted splits, stale pricing, or missing custodian feeds.

Output format:
- Filing Applicability & Deadline Box: Quarter End | 45-Day EDGAR Due Date | Total Discretionary 13(f) FMV | $100M Threshold Status | Filing Required (Yes / Monitor / Needs Confirmation)
- Aggregated Reportable 13(f) Summary Table: CUSIP | Issuer & Class | Put/Call | Total Shares/Principal | FMV (USD) | Discretion | Voting (Sole/Shared/None) | De Minimis Eligible? | Flags
- Exclusions & Exceptions Table: Issue Type (Missing CUSIP / Non-13(f) / Non-Discretionary / Short / Voting Mismatch / QoQ Outlier) | Account or Security | Detail | Action Needed
- CCO & Operations Pre-Filing Sign-Off Checklist (including EDGAR CIK/CCC check, confidential treatment request check if applicable, and Form 13F-HR XML validation)

Rules:
- Cite exact CUSIPs, share counts, dollar totals, and Rule 13f-1 / Form 13F Special Instructions for every exception.
- Never net short positions against long positions or omit a position without listing it explicitly in the exclusions/de minimis table.
- Separate observed data anomalies from legal determinations (such as shared investment discretion or confidential treatment requests), which require CCO or securities counsel approval.
```

## FAQ

### Does Form 13F report market values in thousands or exact dollars?

Exact dollars rounded to the nearest dollar. Under the SEC’s Form 13F amendments effective January 3, 2023, managers must report fair market value to the nearest dollar rather than rounding to the nearest thousand.

### Should short positions be netted against long positions in the same CUSIP?

No. Under Form 13F Special Instructions, managers must report only long positions and must not subtract short positions from long holdings in the same security.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
