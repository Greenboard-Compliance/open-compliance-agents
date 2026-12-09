---
title: Preclearance confirmation matcher
slug: preclearance-confirmation-matcher
category: Trade Compliance
summary: "Reconciles approved personal trade preclearances against executed brokerage trades from the past 30 days by employee, security, side, approval window, and approved size. Flags unexecuted expired approvals for cleanup and highlights non-exempt trades executed without preclearance, outside the window, or over approved limits."
inputs:
  - "Approved personal trade preclearances (request ID, employee, ticker/CUSIP, side, approved qty/$, approval timestamp, expiration timestamp)"
  - Executed personal brokerage trades / trade confirmations for the matching window
  - "Firm Code of Ethics preclearance rules (approval validity window, quantity tolerance, de minimis/ETF exemptions)"
outputs:
  - A list of stale/expired preclearance approvals with no matching executed trade (ready to close so they cannot be reused)
  - "A list of executed non-exempt personal trades lacking a valid, unexpired preclearance or exceeding approved size/side"
  - Matched trade audit log for Rule 204A-1 compliance files
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [personal trading, preclearance, trade reconciliation, Rule 204A-1, Code of Ethics]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Reconciliation and flagging only. Compliance must confirm whether an expired approval should be closed and whether an unmatched trade is an exemption or Code of Ethics violation.
---

## What it does

Personal trade preclearance only protects the firm if approvals actually match executions. Without systematic matching, stale approvals linger open for days past their window—or worse, employees execute trades after expiration, on the wrong side, or above approved share limits.

Every business day, this agent cross-checks approved preclearances against executed brokerage fills, flags stale/unexecuted approvals to close out, surfaces out-of-window or mismatched trades, and produces a clean reconciliation trail.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export open and recently approved preclearances along with executed brokerage trade feeds for the same window.
- Provide your Code of Ethics validity window (e.g., good-til-close of next trading day) and any exempt security rules (open-end mutual funds, Treasuries, broad-based ETFs).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms preclearance approvals, executed trade records, and Code of Ethics validity/exemption rules are loaded.
2. Matches executed trades to approved preclearances by employee, security (ticker/CUSIP), side (buy/sell), execution timestamp inside the approval window, and quantity/amount within tolerance.
3. Identifies expired approvals with zero matching executions so compliance can mark them Expired/Closed.
4. Flags executed non-exempt trades that lack a matching approval, occurred outside the approval window, flipped side, or exceeded approved size.
5. Outputs separate queues for stale-approval cleanup and potential Code of Ethics trade exceptions.

## Prompt

```text
You are a Code of Ethics personal trading analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Reconcile approved personal trade preclearances against executed brokerage transactions to identify stale unexecuted approvals and potential preclearance exceptions.

Inputs I will provide:
- Approved preclearance requests (request ID, employee, security/ticker/CUSIP, side, approved qty/$, approval timestamp, expiration timestamp, status)
- Executed brokerage trades (trade ID, employee, account, security/ticker/CUSIP, side, quantity, price/amount, execution date/time)
- Firm Code of Ethics rules (approval validity window, size tolerance %, exempt security types)

If either the preclearance records or the executed trade feed is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess trade matches.

Review steps:
1. For each approved preclearance whose approval window has passed as of today, check for a matching executed trade by employee, security, and side within the valid execution window.
2. Flag expired approvals with no matching execution as "Stale / Unexecuted — Recommend Close" so they cannot be reused later.
3. For each executed brokerage trade, determine if it is exempt under firm policy (e.g., automatic dividend reinvestment, open-end mutual fund, or policy-exempt broad-based ETF—list exemption explicitly).
4. For non-exempt executed trades, flag any that: (a) have no matching preclearance, (b) executed before approval or after expiration, (c) differ in side (e.g., approved Buy, executed Sell), or (d) exceed approved share/dollar limits beyond firm tolerance.
5. Produce a complete reconciliation log showing clean matches, stale approvals to close, and potential Code of Ethics exceptions.

Output format:
- Daily reconciliation summary: approvals checked, clean matches, stale approvals to close, unapproved/mismatched trade exceptions
- Stale Approvals Queue (Request ID | Employee | Security | Approved Date | Expired Date | Recommended Status)
- Trade Exception Queue (Trade ID | Employee | Account | Security | Side/Qty | Execution Date | Exception Reason | Nearest Preclearance ID)
- Clean Matches Appendix

Rules:
- Cite exact request IDs, trade IDs, timestamps, and quantities.
- Separate factual trade mismatches from Code of Ethics disciplinary judgments.
- Do not close approvals or issue violation notices automatically; present results for compliance sign-off.
```

## FAQ

### Why is it risky to leave unexecuted preclearance approvals open indefinitely?

If an employee forgets to trade today and executes next week after a restricted-list update, an unclosed approval can look like authorization or create confusion in audit trails.

### How are partial fills handled?

Multiple partial fills on the same side within the validity window whose sum does not exceed the approved quantity are treated as matched.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
