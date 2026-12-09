---
title: Personal trade pre-clearance check
slug: trade-pre-clearance
category: Trade Compliance
summary: "Evaluates an employee’s personal trade pre-clearance request against active restricted and watch lists, client trade blackout windows, minimum holding periods, short-swing rules, and IPO/private-placement bans. Flags any rule conflict and outputs an Approve, Deny, or Escalate decision memo with rule citations."
inputs:
  - "The employee’s pre-clearance request (employee, role, account, security/ticker/CUSIP, side, quantity/amount, IPO/private placement flag)"
  - Your firm’s active restricted list and watch list
  - Recent/planned client trades in the security and the employee’s prior trades in the same security (for blackout and short-term holding checks)
  - Your firm’s Code of Ethics personal trading rules
outputs:
  - "A clear recommendation (Approve, Deny, or Escalate for Compliance Review) citing every rule checked"
  - "Pass/fail breakdown across restricted list, client blackout window, minimum holding period, and IPO/private-offering rules"
  - A complete timestamped pre-clearance review record ready for books and records
cadence: Per request
integrations: [Upload files, Any MCP connector]
tags: [personal trading, pre-clearance, Rule 204A-1, blackout period, Code of Ethics]
featured: true
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Decision-support only. A qualified compliance reviewer must issue the final pre-clearance determination and verify any watch-list or blackout nuance.
---

## What it does

Reviewing personal trade pre-clearance requests manually means checking five places every time: the restricted list, the watch list, client trading blackouts, the employee’s own 30/60-day holding-period history, and special rules for IPOs or private placements.

This agent runs every check in sequence against a single pre-clearance request, cites the exact policy section and trade/list record behind each pass or fail, and generates a structured recommendation (Approve, Deny, or Escalate) ready to archive under SEC Rule 204A-1.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Supply the incoming pre-clearance request along with your active restricted/watch lists, recent/pending client orders, and the employee’s recent trading history in that security.
- Ensure your Code of Ethics parameters (blackout days before/after client trades, short-term profit/holding period in days, de minimis exemptions) are included.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies all required inputs—request details, restricted/watch lists, client trade window, employee trade history, and Code of Ethics rules—are present, stopping if any critical list is missing.
2. Checks the security against the active Restricted List and Watch List (by ticker, CUSIP, and issuer).
3. Checks client trade blackout windows (e.g., X days before/after any client order in the same security).
4. Checks the employee’s prior trades for minimum holding period or short-swing profit restrictions, plus IPO/limited-offering prohibitions.
5. Outputs a structured decision memo (Approve / Deny / Escalate) with rule-by-rule evidence.

## Prompt

```text
You are a Code of Ethics compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Evaluate an employee's personal trade pre-clearance request against the firm's restricted list, blackout periods, holding-period rules, and Code of Ethics.

Inputs I will provide:
- Employee pre-clearance request (employee name, role/access-person status, account, security/ticker/CUSIP, side Buy/Sell/Option, quantity/value, IPO or private placement indicator)
- Active restricted list and watch list
- Recent and pending client orders/trades in the security (covering the blackout window)
- Employee's recent executed trades in the security (covering the holding-period window)
- Firm Code of Ethics rules (blackout days, minimum holding period, de minimis exceptions, IPO/private placement rules)

If the request details, restricted/watch list, or Code of Ethics rules are missing, stop and ask me to upload them or connect the MCP server that holds them before making any recommendation. Never assume a list is empty if it was not provided.

Review steps:
1. Check Restricted & Watch Lists: match ticker, CUSIP, and issuer name. (If on Restricted List -> recommend Deny; if on Watch List -> recommend Escalate/Deny without tipping off the employee about the watch list.)
2. Check Client Blackout Window: verify whether any client account traded or has pending orders in the same security (or related derivative) within the policy blackout window before/after today. Check if a de minimis exception applies.
3. Check Short-Term Holding Period: if selling (or covering/buying back), check whether the employee held the position for the Code of Ethics minimum holding period (e.g., 30 or 60 days).
4. Check Special Prohibitions: flag IPO allocations (generally prohibited under Rule 204A-1 / FINRA Rule 5130) or private placements requiring enhanced review.
5. Synthesize a single recommendation: Recommend Approve (with validity window), Recommend Deny (citing the non-sensitive rule), or Escalate to Compliance Officer.

Output format:
- Pre-Clearance Decision Summary: Request ID | Employee | Security & Side | Recommendation | Validity Window (if approved)
- Rule-by-Rule Check Table: Check | Policy Rule | Evidence Inspected | Result (Pass / Fail / Review)
- Compliance Notes & Books-and-Records Summary (with careful reminder not to disclose confidential watch-list status to the employee)

Rules:
- Cite exact policy sections, list entries, and trade IDs behind every check.
- Never disclose watch-list status in draft employee-facing denial text.
- Final approval or denial must be signed off by an authorized compliance officer.
```

## FAQ

### Why must compliance avoid telling an employee their trade was denied because a stock is on the watch list?

Watch lists often track confidential firm research or MNPI; telling an employee a security is on the watch list can inadvertently tip them off to nonpublic firm activity.

### What happens if client trade history is not provided?

The agent will stop or explicitly flag the blackout check as Unverified rather than recommending approval blindly.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
