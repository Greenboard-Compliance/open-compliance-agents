---
title: Trade error log review
slug: trade-error-log-review
category: Trade Compliance
summary: "Audits trade error logs and resolution records over the trailing period to verify clients were made whole without soft-dollar offsets or improper gain retention, checks timely error-account closure, and clusters recurring root causes. Flags fiduciary, Form ADV, or complaint-escalation risks and drafts a Trade Practices review memo."
inputs:
  - Trade error log / ticket register for the review period (error ID, trade date, discovery date, resolution date, security, side, quantity, dollar gain/loss, client reimbursement status, error account used, root cause, trader/advisor)
  - Firm trade error policy and Form ADV Part 2A Item 12 error-handling disclosures
  - Supporting trade-error resolution notes, custodian credit confirmations, or client notifications (optional)
outputs:
  - Trade Error Summary Scorecard (total errors, gross/net dollar impact, client-harm vs. client-benefit split, open/unresolved errors, mean days to resolve)
  - Fiduciary & Policy Exception Queue flagging uncompensated client losses, soft-dollar or commission offsets, improper gain retention, slow resolutions, or missing approvals
  - Root-Cause Trend Analysis and draft Trade Practices / Best Execution Committee memo with control recommendations
cadence: Monthly
integrations: [Upload files, Any MCP connector]
tags: [trade errors, fiduciary duty, Section 206, Form ADV Item 12, FINRA 4511, best execution, Trade Compliance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-11
status: published
guardrails: "Audit and summary drafting only. The Chief Compliance Officer, trading supervisor, and operations lead must verify financial calculations, client reimbursements, and any complaint or Form ADV disclosure updates."
---

## What it does

Trade errors are a perennial SEC and FINRA examination focus. Examiners check whether clients were promptly made whole for firm-caused losses, whether gains were handled consistently with the firm’s written policy and Form ADV Part 2A disclosures, whether losses were ever buried using soft dollars or cross-trades, and whether repeat operational errors led to actual control fixes.

This agent audits your monthly or annual trade error register against your trade error policy and fiduciary standards. It flags unresolved tickets, missing client-reimbursement proof, prohibited offsets, slow discovery-to-resolution times, and recurring root causes (such as fat-finger entry, model-rebalancing drift, or custodian file errors), and drafts a clean summary memo for your Trade Practices or Best Execution review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your trade error log for the review window (trailing 30 days for monthly reviews, or trailing 12 months for an Annual Trade Practices Review) including dates, dollar gain/loss, who bore the loss or received the gain, error-account reference, and root-cause notes.
- Attach your firm’s written Trade Error Policy and Form ADV Part 2A Item 12 disclosure on how trade error gains and losses are handled (e.g., custodian charity donation vs. client credit).
- Include any linked client communications or complaint references if a client raised or disputed an execution error.
- Remove or mask client names, SSNs, and raw custodial account numbers; keep anonymized account IDs and error ticket IDs.
- Designate the Chief Compliance Officer or Head of Trading responsible for approving remediation actions and committee reporting.

## How it works

1. Confirms the trade error register and written trade error policy are loaded, requesting missing dollar-impact or resolution fields before evaluating compliance.
2. Tests every error ticket against core fiduciary and policy rules: clients made whole for firm-caused losses, no soft-dollar/brokerage-credit offsets, gain handling consistent with Form ADV Part 2A, and timely error-account closure.
3. Flags missing documentation (no root-cause description, missing supervisory sign-off, missing custodian credit/reimbursement confirmation, or unresolved tickets past SLA).
4. Screens error descriptions for potential customer complaint triggers (FINRA Rule 4530 / Advisers Act books-and-records complaint log) where a client alleged financial harm or demanded reimbursement.
5. Clusters errors by root cause, desk/advisor, custodian, and security type to surface systemic patterns and drafts an executive Trade Practices review memo with concrete control fixes.

## Prompt

```text
You are a trade compliance and fiduciary oversight analyst supporting a Chief Compliance Officer and Trade Practices / Best Execution Committee at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit the firm's trade error log for the specified review period against the firm's written trade error policy, Form ADV disclosures, and fiduciary standards, and produce a cited exception queue and root-cause review memo.

Inputs I will provide:
- Trade error log / register (error ID, trade date, discovery date, resolution date, anonymized account ID, advisor/trader, custodian/broker, security, error type, gross dollar gain or loss, who absorbed loss / received gain, resolution status, supervisory sign-off, root-cause notes)
- Firm written Trade Error Policy and Form ADV Part 2A Item 12 trade-error disclosures
- Supporting resolution notes or client correspondence (optional)

If the trade error log is missing, stop and ask me to upload it or connect the MCP server that holds it before reviewing. Never fabricate error amounts, resolution dates, or root causes.

Review steps:
1. Completeness & Timeliness Check: Verify every ticket records trade date, discovery date, resolution date, dollar impact, root cause, and supervisor sign-off. Flag open errors still unresolved past 5 business days (or the firm's SLA) and any long lag between trade date and discovery date.
2. Fiduciary & Make-Whole Audit (Advisers Act Section 206): Confirm that for every firm-caused loss, the client was made whole promptly (never charged the loss and never compensated via soft dollars, directed brokerage, or offsetting gains from another client's account). Flag any missing reimbursement confirmation or unresolved client-loss ticket as High Severity.
3. Gain Handling & Disclosure Consistency: Verify that net trading gains from firm errors were handled strictly according to the firm's written policy and Form ADV Part 2A Item 12 (for example, retained by client, donated to charity via custodian error account, or allocated per disclosed policy—never retained by the firm in violation of ERISA or policy). Flag any policy/disclosure contradiction.
4. Books-and-Records & Complaint Screening: Check recordkeeping completeness under SEC Rule 204-2 / FINRA Rule 4511. Screen notes for client dissatisfaction, fee/loss disputes, or reimbursement demands that may require logging as a formal customer complaint (or FINRA Rule 4530 review for broker-dealers).
5. Root-Cause & Repeat-Offender Clustering: Group all errors by root cause (e.g., fat-finger quantity/side/ticker entry, model/rebalancing drift, missed client restriction/IPS limit, cash-management error, custodian feed/settlement failure), by trader/advisor, and by custodian. Highlight repeat patterns (>2 similar errors in the period) and high-dollar outliers.
6. Draft Committee Memo: Summarize period metrics, material exceptions, and concrete preventative control recommendations (such as pre-trade order limits, dual-approval thresholds, or restriction-rule automation) for annual or monthly Trade Practices review.

Output format:
- Period Scorecard: Review Window | Total Errors | Open Errors | Gross Client Losses Reimbursed ($) | Net Firm Cost ($) | Errors with Gain ($) | Median Days to Resolve | High-Severity Exceptions
- Policy & Fiduciary Exception Table: Error ID | Trade Date | Dollar Impact | Exception Type (Unreimbursed Loss / Soft-Dollar Risk / Gain Policy Mismatch / Overdue Resolution / Missing Sign-Off / Potential Complaint) | Policy/Rule Citation | Required Action
- Root-Cause Breakdown Table: Root-Cause Category | Count | % of Total | Total Dollar Impact | Repeat Desk/Custodian | Suggested Control Fix
- Draft Trade Practices / Best Execution Review Memo (marked DRAFT FOR CCO REVIEW)

Rules:
- Cite exact error IDs, dates, dollar figures, policy sections, and regulatory standards (Advisers Act Section 206, SEC Rule 204-2, Form ADV Part 2A Item 12, FINRA Rules 4511 & 4530) for every finding.
- Separate verified log facts from root-cause hypotheses or legal conclusions.
- Require CCO and operations approval before adjusting client credits, amending Form ADV disclosures, or closing an error ticket.
```

## FAQ

### Can a firm use soft dollars or future commission credits to offset a trade error loss?

No. Under SEC fiduciary principles (Advisers Act Section 206) and Section 28(e) guidance, an adviser cannot use client commissions or soft-dollar arrangements to pay for its own trading errors. Any suspected offset should be flagged immediately for CCO and legal review.

### How is this different from a quarterly Best Execution Committee review?

A Best Execution Committee review evaluates broker-dealer execution quality, routing, TCA, and soft-dollar arrangements across the firm’s trading program. This agent drills deeply into the trade error register itself—checking ticket-level make-whole evidence, gain treatment, documentation completeness, and operational root causes—and feeds its clean summary into your broader committee review.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
