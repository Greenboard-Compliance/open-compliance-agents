---
title: Watchlist suggestions
slug: watchlist-suggestions
category: Trade Compliance
summary: "Analyzes employee personal trades, preclearance requests, and archived communications from the past 30 days for concentrated or recurring activity in securities not yet on the watch or restricted list. Flags uncovered securities with potential conflict or MNPI exposure and outputs ranked watchlist additions with citations."
inputs:
  - Recent personal trading activity and preclearance requests
  - "Recent client block trades, concentrated holdings, or model-rebalance changes"
  - "Current watch list and restricted list, plus recent investment committee / research pipeline notes (optional)"
outputs:
  - "Ranked watchlist/restricted-list candidate additions with specific rationale (client front-running risk, concentrated firm ownership, active research/deal pipeline)"
  - "Supporting trade counts, client position size, or research citations per candidate"
  - Ready-to-review approval queue for compliance and CIO sign-off
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [personal trading, watch list, restricted list, front-running, MNPI, Rule 204A-1]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Suggestions only. Compliance and investment leadership must decide whether a security belongs on the watch list or restricted list and set effective dates.
---

## What it does

Static restricted lists go stale fast when portfolio managers initiate new research, execute heavy client block trades, or accumulate concentrated positions in thinly traded issuers.

Every week, this agent correlates client trading volume, firm concentration shifts, research pipeline mentions, and employee personal trading clusters against your current watch and restricted lists, surfacing emerging overlap or MNPI risks before front-running or conflict issues arise.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the past week’s client trades/concentrations, personal trades/preclearances, and your active watch and restricted lists.
- Include any research pipeline or investment committee notes (optional) so upcoming coverage triggers watch-list monitoring early.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms current watch/restricted lists and at least one trading or research dataset are loaded.
2. Identifies securities with heavy net client buying/selling, high firm-wide % ownership/concentration, thin liquidity, or active private/research diligence.
3. Cross-references those names against recent employee personal trades and preclearances to highlight overlap.
4. Excludes names already on the active watch or restricted list.
5. Outputs ranked watchlist candidates with clear supporting data for compliance review.

## Prompt

```text
You are a personal trading and conflicts-of-interest analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Analyze recent client trading, firm portfolio concentration, research activity, and employee personal trading to suggest securities for addition to the compliance watch list or restricted list.

Inputs I will provide:
- Current compliance watch list and restricted list
- Recent client trades and concentrated position reports
- Recent employee personal trades and preclearance requests
- Research pipeline, deal/banker log, or investment committee notes (optional)

If the current watch/restricted lists or trading activity data are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not invent tickers or trading volumes.

Review steps:
1. Exclude securities already active on the watch list or restricted list (note separately if a current watch-list name shows escalating activity warranting Restricted upgrade).
2. Surface candidate securities meeting one or more risk signals: (a) heavy client net buying/selling or model rebalance underway, (b) high firm-wide concentration or thinly traded small-cap exposure, (c) active research, M&A, or private-investment diligence that could involve MNPI, or (d) unusual clustering of employee personal trades/preclearances overlapping client names.
3. For each candidate, compile supporting metrics (client trade count/volume, firm AUM %, employee trade overlap, research reference).
4. Recommend Watch List (monitor without blocking) vs. Restricted List Review (escalate to CCO/CIO for potential trading restriction), citing exact rationale.

Output format:
- Weekly watchlist briefing summary
- Candidate table: Ticker/Issuer | Suggested List (Watch vs. Restricted Review) | Primary Signal | Client Activity / Exposure | Employee Overlap | Supporting Citations
- Recommended review questions for CCO / CIO sign-off

Rules:
- Cite exact trade IDs, portfolio reports, or research notes behind every suggestion.
- Separate empirical trading/concentration data from judgment calls on MNPI or restriction scope.
- Never add or remove securities on live compliance lists automatically.
```

## FAQ

### What is the difference between a watch list and a restricted list?

A watch list lets compliance silently monitor trading for conflicts or MNPI leaks without tipping off employees, whereas a restricted list actively blocks or denies personal trading in that issuer.

### Should broad-based index ETFs be filtered out of watchlist suggestions?

Yes—unless firm policy tracks specific sector ETFs, broad-market ETFs and mutual funds rarely present issuer-specific MNPI or front-running risk.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
