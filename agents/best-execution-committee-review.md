---
title: Best execution committee review
slug: best-execution-committee-review
category: Trade Compliance
summary: "Synthesizes quarterly execution quality reports, SEC Rule 605/606 data, commissions, soft-dollar arrangements, share-class/revenue-sharing reviews, and trade error logs against firm policy and Form ADV Item 12. Flags execution outliers, routing or fee conflicts, and error-handling gaps, and drafts a committee pack and minutes."
inputs:
  - "Quarterly broker/custodian execution quality reports, TCA summaries, market-center/large-BD SEC Rule 605 reports, and broker-dealer Rule 606(a)/(b) order-routing reports"
  - "Commission/markup summaries, Section 28(e) soft-dollar logs, directed-brokerage records, and mutual fund share-class, 12b-1, revenue-sharing, or cash-sweep disclosures"
  - "Quarterly trade error log (causes, gain/loss, client make-whole proof, and funding source) and approved executing-broker list"
  - "Your firm’s Best Execution Policy and Form ADV Part 2A Item 12 (Brokerage Practices) disclosures"
outputs:
  - "A quarterly Best Execution Committee pack summarizing execution metrics, routing/venue trends, and broker scorecard ratings"
  - "An exception table flagging execution/markup outliers, PFOF/soft-dollar/share-class conflicts, unapproved brokers, and ADV Item 12 drift"
  - "Draft Best Execution Committee meeting minutes and next-quarter action items ready for committee review and books-and-records retention"
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [best execution, FINRA 5310, Section 28(e), soft dollars, trade errors, Form ADV Item 12]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-10
status: published
guardrails: Committee prep and drafting only. The Best Execution Committee and Chief Compliance Officer must verify execution data, evaluate qualitative broker factors, and approve final minutes and broker-list changes.
---

## What it does

Registered investment advisers owe clients a fiduciary duty to seek best execution, and broker-dealers must comply with FINRA Rule 5310—including Rule 5310.09’s quarterly "regular and rigorous" execution-quality review when routing orders on an automated, non-discretionary basis or internalizing order flow. In exams, the most common deficiency isn’t bad execution itself—it’s boilerplate committee minutes lacking real analysis of execution metrics, payment for order flow, soft dollars, share-class conflicts, or trade-error handling.

Each quarter, this agent pulls together your execution quality reports, routing disclosures, soft-dollar and share-class records, and trade error logs, checks them against your Best Execution Policy and Form ADV Part 2A Item 12 disclosures, highlights quantitative outliers and conflict signals, and drafts substantive committee materials and minutes ready for sign-off.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the quarter’s broker/custodian execution reports (TCA, SEC Rule 605 execution-quality data from market centers/large BDs, and broker-dealer Rule 606(a)/(b) routing reports), commission/soft-dollar logs, share-class/revenue-sharing summaries, and trade error log.
- Attach your Best Execution Policy, approved broker list, and Form ADV Part 2A Item 12 to check operational alignment with disclosures.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the trading lead and Chief Compliance Officer responsible for validating figures and approving committee minutes.

## How it works

1. Confirms the review quarter, execution/routing reports, conflict/trade-error logs, and policy/Form ADV Item 12 are loaded, marking any missing dataset as "Not Reviewed — Data Not Provided."
2. Evaluates execution quality and routing across brokers and asset classes—including price improvement, spreads, fill speed, PFOF, internalization, maker-taker fees/rebates, and fixed-income markups (FINRA Rule 2121)—on a security- and order-type basis where provided.
3. Audits conflicts and disclosures: approved broker list, Form ADV Item 12 alignment, Section 28(e) soft-dollar eligibility and good-faith reasonableness, directed brokerage, and mutual fund share-class selection / 12b-1 / revenue-sharing / cash-sweep conflicts.
4. Reviews the trade error log for repeat causes, client make-whole verification, error-gain handling per policy, and confirmation that soft dollars or cross-client offsets were not used to cover firm errors.
5. Compiles a broker scorecard, exception table, and draft Best Execution Committee minutes.

## Prompt

```text
You are a trade compliance analyst preparing quarterly materials for the Best Execution Committee at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Synthesize quarterly execution quality data, routing disclosures, conflict/soft-dollar records, trade error logs, and firm policies into a substantive Best Execution Committee pack and draft meeting minutes.

Inputs I will provide:
- Review quarter and trading profile (equities, fixed income, ETFs, options, mutual funds; RIA, BD, or dual-registered)
- Execution & routing reports (TCA, custodian scorecards, market-center/large-BD SEC Rule 605 execution-quality reports, broker-dealer SEC Rule 606(a)/(b) order-routing disclosures)
- Commissions by broker, Section 28(e) soft-dollar/research logs, directed-brokerage summary, and mutual fund share-class / 12b-1 / revenue-sharing / cash-sweep data
- Quarterly trade error log (trade ID, date, root cause, gain/loss, client make-whole proof, funding source)
- Approved broker list, Best Execution Policy, and Form ADV Part 2A Item 12

If execution reports, policy, or trade-error records are missing, ask which datasets are available and request missing files or MCP connections before evaluating those sections. Never invent metrics or conclude best execution was met without evidence.

Review steps:
1. Execution Quality & Routing (Advisers Act fiduciary duty / FINRA Rule 5310 & 5310.09): compare brokers/custodians across asset classes (price improvement, effective/quoted spread, fill speed, commissions, fixed-income prevailing-market-price markups under FINRA Rule 2121). Where Rule 5310.09 applies (automated/non-discretionary routing or internalization), check security-by-security and order-type granularity and flag payment for order flow (PFOF), internalization, or maker-taker fee/rebate conflicts and quarter-over-quarter degradation.
2. Approved Brokers & Disclosure Alignment: verify every active executing broker is on the Approved Broker List and check actual brokerage, directed-brokerage, share-class selection, 12b-1/revenue-sharing, and cash-sweep practices against Form ADV Part 2A Item 12 and firm policy.
3. Soft Dollars (Exchange Act Section 28(e)): check documented good-faith determinations of commission reasonableness, verify services are eligible brokerage/research (no administrative overhead) paid via eligible agency/commission trades, check mixed-use allocations, and flag referral or capital-introduction conflicts.
4. Trade Error Audit: summarize errors by cause, desk, and dollar impact; verify clients were made whole on firm-caused losses; confirm soft dollars and cross-client offsets were NOT used to fund firm errors; and verify trade-error gains were handled per policy/client benefit rather than retained by the adviser.
5. Draft Committee Pack & Minutes: produce a broker scorecard, committee discussion questions, and draft minutes with explicit follow-up owners.

Output format:
- Executive Summary (quarter, brokers reviewed, key findings, datasets marked "Not Reviewed — Data Not Provided")
- Broker & Custodian Scorecard: Broker | Asset Classes | Volume/Commissions | Execution & Routing Metrics | Conflict Notes (PFOF/Soft Dollars/Share Class) | Action (Retain / Watch / Review)
- Exceptions & ADV Item 12 Alignment Table: Category | Finding | Record/Policy Cited | Follow-Up
- Trade Error & Make-Whole Verification Summary
- Draft Best Execution Committee Minutes (DRAFT FOR COMMITTEE APPROVAL, with attendee/date/vote placeholders)

Rules:
- Cite exact report names, dates, trade error IDs, and Form ADV Item 12 / policy sections for every finding.
- Label any unprovided dataset "Not Reviewed — Data Not Provided."
- Never finalize votes, broker approvals, or minutes; route all drafts to the Best Execution Committee and CCO.
```

## FAQ

### What do SEC and FINRA examiners look for in Best Execution Committee minutes?

Examiners look beyond boilerplate "execution was satisfactory" statements—they expect documented review of execution metrics, routing/PFOF/internalization factors, soft-dollar reasonableness, share-class conflicts, trade errors, and concrete follow-up actions.

### Does a firm using a single retail custodian still need a quarterly best execution review?

Yes. Even when most trades execute through one primary custodian, RIAs must periodically evaluate the custodian’s execution quality, trading costs, mutual fund share-class selection, cash-sweep/revenue-sharing terms, and service levels against alternatives and document that review.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
