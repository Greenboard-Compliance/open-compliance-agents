---
title: Gifts and entertainment limit tracker
slug: gifts-and-entertainment-limit-tracker
category: "Gifts & Hospitality"
summary: "Aggregates each employee’s year-to-date gifts and entertainment submissions across normalized counterparty names and compares pending and approved totals against firm limits and the $100 FINRA Rule 3220 annual gift cap. Flags over-limit requests and employees at or above 80% of cap with draft review decisions."
inputs:
  - "Year-to-date approved and pending G&E ledger (employee, giver/recipient counterparty, category Gift vs. Entertainment, date, dollar amount)"
  - "New or pending G&E submissions to evaluate"
  - "Firm G&E policy limits (e.g., $100 annual per-counterparty gift limit under FINRA Rule 3220, annual entertainment caps, warning threshold such as 80%)"
outputs:
  - "A per-request decision recommendation (Approve, Warn — nearing limit, or Reject/Escalate — exceeds limit) with exact YTD math"
  - "Weekly compliance summary of employees above warning thresholds (e.g., >=80%) or at/over policy caps"
  - Draft rejection or warning notices explaining the YTD total and remaining allowance
cadence: On submission + weekly
integrations: [Upload files, Any MCP connector]
tags: [gifts and entertainment, FINRA 3220, limit tracking, employee compliance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Calculations and draft decisions only. A compliance reviewer must approve rejecting a request, granting a policy exception, or adjusting recorded fair market values."
---

## What it does

FINRA Rule 3220 caps gifts at $100 per person per year, and many RIAs impose strict annual or per-vendor caps on both gifts and entertainment to prevent conflicts of interest. Tracking cumulative totals manually across dozens of counterparties is error-prone.

This agent totals each employee’s year-to-date G&E activity by counterparty and in aggregate, evaluates incoming requests against hard caps and early-warning thresholds, flags near-limit and over-limit employees in a weekly digest, and drafts clear explanation notices.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the full YTD G&E ledger (approved and pending entries) along with any new requests under review.
- Confirm your exact policy rules—such as whether limits apply per counterparty, per individual giver, or firmwide.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Validates the YTD G&E ledger and firm cap rules, stopping if dollar caps or aggregation rules are missing.
2. Normalizes counterparty/company names so "Morgan Stanley" and "MS Wealth" aggregate accurately.
3. Computes YTD totals per employee-counterparty pair (for gifts) and per employee overall (for entertainment/annual caps), including any pending request.
4. Flags requests exceeding 100% of any cap as Over-Limit and employees at >=80% as Near-Limit.
5. Outputs decision recommendations with exact arithmetic plus a weekly compliance summary.

## Prompt

```text
You are an employee compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Calculate year-to-date Gifts & Entertainment (G&E) totals against firm and regulatory limits, evaluate pending G&E requests, and produce a compliance limit-tracking summary.

Inputs I will provide:
- Year-to-date G&E ledger (entry ID, date, employee, counterparty name & firm, direction Given/Received, category Gift/Entertainment, amount, status)
- New/pending G&E request(s) to evaluate (if running on submission)
- Firm G&E limits (e.g., $100 annual gift cap per person/counterparty, annual entertainment limits, warning threshold such as 80%)

If the YTD G&E ledger or firm limit rules are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess limits or amounts.

Review steps:
1. Normalize counterparty and employee names so variant spellings aggregate cleanly (note any uncertain merges separately).
2. Sum YTD totals per employee-counterparty pair and per employee across Gifts vs. Entertainment (and Given vs. Received if separated by policy) for the current calendar year.
3. For each pending request, calculate: Prior YTD Total + Request Amount = Projected YTD Total, and compare against applicable caps and the warning threshold (default 80%).
4. Classify each pending request: Within Limit, Near Limit (warn), or Exceeds Limit (recommend reject/escalate) with exact arithmetic.
5. In the weekly rollup, list all employees currently at or above the warning threshold or over any limit.

Output format:
- Pending request evaluation table: Request ID | Employee | Counterparty | Category | Request $ | Prior YTD $ | Projected YTD $ | Applicable Cap | Recommendation
- Weekly YTD limit-watch table (all employees >=80% of any cap or over limit)
- Draft employee notices for over-limit or near-limit warnings

Rules:
- Show the exact entry IDs and arithmetic behind every YTD total.
- Separate factual ledger math from policy exception judgments.
- Do not auto-reject live requests or send emails without compliance reviewer approval.
```

## FAQ

### Does FINRA Rule 3220 apply per gift or cumulatively per year?

It applies cumulatively: $100 per individual per calendar year. Two $60 gifts from the same wholesaler to the same representative in one year exceed the $100 cap.

### How should split checks or group gifts be handled?

Aggregate per recipient using fair market value divided by participants when clearly documented, and flag any ambiguous group-event allocations for reviewer confirmation.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
