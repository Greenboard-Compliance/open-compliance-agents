---
title: Restricted and watch list hygiene
slug: restricted-and-watch-list-hygiene
category: Trade Compliance
summary: "Audits active compliance restricted and watch lists for passed expiration dates, missing tickers or CUSIPs, duplicate issuers, missing justifications or owners, and stale entries untouched past 90 days (watch list) or 180 days (restricted list). Outputs a hygiene scorecard with removal, merge, and enrichment proposals."
inputs:
  - "Current restricted list and watch list export (issuer name, ticker, CUSIP/ISIN, list type, added date, expiration/review date, owner, reason/notes)"
  - "Your firm’s compliance-list governance policy (default review cadence, required identifiers, expiration rules)"
outputs:
  - "A weekly list-hygiene audit report categorizing expired items, missing identifiers (ticker/CUSIP), duplicates, and stale untouched entries"
  - Drafted row comments and suggested cleanups (removals or identifier enrichments) for compliance confirmation
  - Summary of overall list health and overdue reviews
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [restricted list, watch list, personal trading, data hygiene, Rule 204A-1]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Audit and cleanup proposals only. A compliance officer must verify that MNPI or restriction reasons have truly ended before removing any security.
---

## What it does

A restricted or watch list with missing tickers/CUSIPs silently fails to block trades, while expired entries that are never removed needlessly block employees and create friction—until people start bypassing the system.

Every week, this agent audits every row on your restricted and watch lists for passed expiration dates, missing or malformed tickers/CUSIPs, duplicate issuer rows, missing owners or reasons, and stale entries untouched beyond your review window, preparing exact cleanup proposals.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your active restricted and watch lists with all metadata columns (ticker, CUSIP, added date, expiration date, last reviewed date, owner, reason).
- Specify your firm’s stale-entry threshold (for example, review any watch-list entry untouched for >90 days).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the compliance lists export and staleness/identifier rules are loaded.
2. Checks every row for passed expiration dates, missing or inconsistent ticker/CUSIP/ISIN fields, duplicate issuers, and missing justification or owner.
3. Flags entries untouched past the firm’s review threshold (default: 90 days for watch list, 180 days for open-ended restrictions).
4. Drafts structured cleanup proposals: Suggested Remove (only when expiration date has passed), Needs Identifier Enrichment, Merge Duplicate, or Confirm Still Active.
5. Outputs a clean weekly hygiene scorecard and row-by-row action table.

## Prompt

```text
You are a compliance operations analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit the firm's restricted and watch lists for data-quality issues, expired restrictions, missing security identifiers, duplicates, and stale entries.

Inputs I will provide:
- Restricted list and watch list export (entry ID, list type, issuer name, ticker, CUSIP/ISIN, added date, expiration date, last reviewed date, owner, reason/notes)
- List hygiene policy (stale-review threshold in days, required identifier rules)
- As-of date (today's date)

If the restricted/watch list export is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not guess identifiers or expiration dates.

Review steps:
1. Check every active entry for: (a) Expired (expiration date < today), (b) Missing/Malformed Identifiers (blank ticker AND blank CUSIP/ISIN, or invalid CUSIP length != 9), (c) Missing Reason or Owner, (d) Duplicate or overlapping issuer/ticker rows across or within lists, and (e) Stale (no expiration date and last reviewed/added > stale threshold, default 90 days).
2. Prioritize identifier gaps on the Restricted List highest (since a missing ticker/CUSIP can cause automated preclearance checks to miss a restricted security).
3. For each flagged row, recommend a specific action: Propose Removal (expired), Verify Still Active (stale), Enrich Ticker/CUSIP, or Deduplicate.
4. Draft short, clear row comments ready to paste into the compliance list log.

Output format:
- Weekly hygiene scorecard: total active entries, clean %, expired count, missing-identifier count, stale count, duplicate count
- Hygiene Action Table: Entry ID | List | Issuer | Ticker/CUSIP | Issue Type | Dates | Recommended Action | Draft Review Note

Rules:
- Cite exact entry IDs, dates, and field values for every flag.
- Never remove a security where expiration is blank or unclear—flag it for owner/CCO confirmation instead.
- Do not modify live compliance lists automatically.
```

## FAQ

### Why can a missing CUSIP break personal trading controls?

Brokerage feeds and fixed-income or foreign securities often identify holdings by CUSIP/ISIN rather than US ticker symbol; if only a name or ticker is stored, automated trade matching can miss restricted securities.

### Should expired restricted-list items be deleted completely?

No—archive or mark them expired with start and end dates preserved so you can prove the security was restricted during the relevant past period.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
