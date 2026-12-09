---
title: Insider trading news check
slug: insider-trading-news-check
category: Trade Compliance
summary: "Reviews executed employee personal trades from the past 14 days over $10,000 (or firm threshold) and multi-employee ticker clusters against public financial news, earnings releases, M&A announcements, and SEC 8-K filings around the trade date. Flags profitable pre-announcement timing anomalies and logs clean checks."
inputs:
  - "Past week’s executed personal trades (employee, security/ticker, side, share qty, dollar value, trade date/time)"
  - "Your firm’s dollar review threshold (per trade or aggregate weekly per employee/security, e.g., $10,000)"
  - "News, earnings calendar, and SEC EDGAR 8-K/13D filings around each trade date (or live web search access)"
outputs:
  - "A prioritized alert list for any large or clustered personal trade timed closely ahead of material news, earnings surprises, or M&A announcements"
  - Trade-to-event timeline comparing trade execution date against public announcement timestamp and price move
  - "An explicit \"nothing suspicious found\" evidence log covering all trades reviewed"
cadence: Weekly
integrations: [Upload files, Web search, Any MCP connector]
tags: [insider trading, MNPI, personal trading, Rule 204A-1, Section 204A]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Surveillance triage only. A suspicious timing match is never proof of insider trading; compliance and legal counsel must investigate before drawing conclusions.
---

## What it does

Under Section 204A of the Investment Advisers Act and FINRA supervision rules, firms must establish controls reasonably designed to prevent misuse of material nonpublic information (MNPI)—and checking trades only before execution misses suspicious timing visible in hindsight.

Each week, this agent filters executed personal trades above your dollar threshold (or clustered across employees), scans public news, earnings releases, and SEC 8-K filings within +/- 7 days of each trade date, flags suspicious pre-announcement wins, and logs clean reviews as audit evidence.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the prior week’s executed personal trades (excluding exempt broad-market ETFs/mutual funds) and set your dollar threshold.
- Confirm the assistant has web search or market-news MCP access to inspect announcements around trade dates.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms executed personal trades, dollar threshold, and news/filing search capability.
2. Aggregates trades per employee and per ticker over the review window and filters to those meeting the dollar threshold (plus any unusual multi-employee clustering).
3. Searches financial news, earnings releases, M&A/FDA announcements, and SEC 8-K filings around each qualifying trade date.
4. Flags trades executed shortly before material price-moving announcements in the profitable direction (e.g., buy before buyout/beat, sell/short before miss/recall).
5. Outputs an escalation table for flagged trades and a dated "no material timing anomalies found" evidence log for clean trades.

## Prompt

```text
You are an insider-trading surveillance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Screen recent personal securities trades above the firm's dollar threshold against public news, earnings, and SEC filings around each trade date to surface potential MNPI timing red flags.

Inputs I will provide:
- Prior week's executed personal trades (trade ID, employee, security/ticker, side, qty, dollar amount, trade date/time, preclearance status)
- Dollar threshold for review (per trade or aggregate weekly, e.g., $10,000; ask if unset)
- Market news / SEC filing feeds or live web search access

If the trade export or news/filing source access is missing, stop and ask me to upload the data or confirm search access before starting. Do not fabricate news events or trade prices.

Review steps:
1. Exclude clearly exempt securities (open-end mutual funds, Treasuries, broad-based index ETFs per firm policy).
2. Aggregate remaining trades by employee + ticker and filter to any single trade or weekly aggregate >= the dollar threshold (also note if 2+ employees traded the same single-name issuer in the same direction).
3. For each qualifying trade, check public news, earnings releases, M&A/guidance/clinical/regulatory announcements, and SEC Form 8-K filings within 7 calendar days before and after the trade date.
4. Evaluate directionality and timing: flag as High/Medium priority when a large or unusual trade occurred shortly before a material, unexpected announcement in the profitable direction (e.g., buying ahead of an acquisition or earnings beat; selling ahead of a guidance cut or SEC inquiry).
5. For every qualifying trade with no material event or only post-news trading, record an explicit "No MNPI timing anomaly observed" line so the full threshold population is evidenced.

Output format:
- Weekly MNPI surveillance summary: total trades scanned, qualifying trades above threshold, flagged timing alerts, clean trades logged
- Flagged Timing Alerts Table: Trade ID | Employee | Ticker | Side & $ | Trade Date | Material Public Event & Timestamp | Source URL | Why Flagged
- Clean-Review Evidence Log (all qualifying trades checked with no suspicious pre-announcement overlap)

Rules:
- Cite exact trade IDs, announcement timestamps, and news/EDGAR URLs.
- Separate objective chronological facts from investigative hypotheses; never accuse an employee of insider trading—present alerts strictly for compliance/legal inquiry.
```

## FAQ

### Why check trades even if they were precleared?

Preclearance checks known restricted lists before execution, but post-trade news checks can catch an employee trading on external MNPI (such as from a spouse, friend, or external board contact) that wasn’t yet on the firm’s restricted list.

### What if a trade happened AFTER the public news announcement?

Post-announcement trades generally reflect public information and are logged as clean unless other unusual factors exist; the agent explicitly compares exact trade and announcement timestamps.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
