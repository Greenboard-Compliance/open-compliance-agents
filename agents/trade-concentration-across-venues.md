---
title: Portfolio concentration across custodians
slug: trade-concentration-across-venues
category: Trade Compliance
summary: "Aggregates client and firm security positions across custodians and venues by normalized CUSIP, ISIN, or ticker at both account and household levels. Flags breaches and near-cap warnings against issuer, sector, and asset-class concentration limits and reports each custodian’s exact slice."
inputs:
  - "Daily position exports from each custodian, prime broker, or execution venue"
  - Client/household-to-account mapping and total household/account market values
  - "Your firm’s IPS and compliance concentration limits (by issuer, sector, asset class, illiquid %, and account type)"
outputs:
  - A combined cross-custodian exposure table aggregating identical issuers/CUSIPs across all venues
  - "A breach and near-breach report listing every account and household over limit with exact % exposure"
  - Supporting position breakdown showing which custodian holds which slice of the breach
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [trading, concentration, IPS, custodians, portfolio compliance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Monitoring and exception reporting only. Portfolio managers and compliance must validate pricing, carve-outs, and client-directed restrictions before trading."
---

## What it does

A single custodian’s compliance report cannot see that a client holds 6% of Apple at Schwab, 5% at Fidelity, and 4% in a held-away 401(k)—quietly putting the household at 15% total exposure against a 10% IPS cap.

This daily agent normalizes CUSIPs and tickers across every custodian and venue, rolls positions up at both the account and household level, checks combined exposures against your IPS and firm concentration rules, and flags every breach with exact venue attribution.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export end-of-day positions from each custodian/venue with CUSIP/ticker, market value, and account ID.
- Provide the account-to-household mapping and your concentration limits (including any client-directed exemptions).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms position files from all custodians, household mappings, and concentration limits are loaded.
2. Normalizes securities by CUSIP/ISIN/ticker across venues so identical issuers aggregate accurately.
3. Computes aggregate market value and % weight by issuer, sector, and asset class at both account and household levels.
4. Compares combined weights against IPS/firm limits and early-warning bands (e.g., within 1% of cap).
5. Outputs a cross-custodian breach table showing the exact slice held at each venue.

## Prompt

```text
You are a portfolio and trading compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Aggregate positions across multiple custodians and trading venues at the account and household level, and check combined exposures against firm and IPS concentration limits.

Inputs I will provide:
- Position files from each custodian/venue (custodian, account ID, account type, ticker/CUSIP, issuer, sector, market value, as-of date)
- Household-to-account mapping (if household-level limits apply)
- Concentration limits by issuer, sector, asset class, or account type (plus any early-warning thresholds and client-directed exemptions)

If position files or concentration limits are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess market values or limits.

Review steps:
1. Verify all custodian files share a consistent as-of date (flag any stale file immediately).
2. Normalize securities by CUSIP/ISIN/ticker across custodians and aggregate market values per issuer and sector at both the individual account level and household level.
3. Compute % weight = Combined Security (or Sector) Market Value / Total Account (or Household) Market Value.
4. Compare combined weights against applicable concentration limits and flag: (a) Active Breaches (> limit), (b) Near Breaches (within 90%–100% of limit), and (c) Exempt/Legacy Concentrated Holdings if flagged in policy.
5. For every breach, show each custodian's contribution so the portfolio manager knows exactly where the exposure sits.

Output format:
- Daily cross-custodian summary: custodians reconciled, accounts/households evaluated, breaches, near-breaches
- Breach & Near-Breach Table: Scope (Account/Household) | Name/ID | Issuer/Sector | Combined $ | Combined % | Limit % | Status | Custodian Breakdown
- Combined Multi-Custodian Exposure Appendix for top flagged names

Rules:
- Show exact dollar values, total portfolio denominators, and custodian source files for every calculation.
- Separate factual weight calculations from rebalancing or suitability recommendations.
- Never place trades or modify IPS restrictions automatically.
```

## FAQ

### Why does aggregating by CUSIP/ISIN matter more than issuer name?

Custodians spell issuer names differently ("Alphabet Inc Cl A" vs. "GOOGL"); matching on CUSIP/ticker ensures multiple share classes or venue labels roll up accurately.

### How should legacy low-basis concentrated stock be treated?

Flag client-directed or tax-sensitive legacy positions in your limits file so the agent separates intentional carve-outs from unintentional drift breaches.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
