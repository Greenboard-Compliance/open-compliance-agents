---
title: Form CRS update check
slug: form-crs-update-check
category: Regulatory Filings
summary: "Compares updates to Form ADV, fee schedules, services, conflicts, or disciplinary history against the current Form CRS across all five required sections. Flags materially inaccurate disclosures, calculates 30-day filing and 60-day retail delivery deadlines, and drafts redlined Form CRS edits within page limits."
inputs:
  - Current filed Form CRS (Customer Relationship Summary)
  - "Proposed or recent changes to Form ADV Part 1A/2A, fee schedules, account minimums, service offerings, revenue-sharing conflicts, or disciplinary disclosures"
  - SEC Form CRS / FINRA instructions (30-day filing trigger and 60-day client communication deadline for material changes)
outputs:
  - A materiality assessment showing whether each change renders Form CRS materially inaccurate
  - "Exact Form CRS item redlines (Items 1–5) plus a draft \"Exhibit of Changes\" summary"
  - Compliance task with exact 30-day filing and 60-day existing-client delivery deadlines
cadence: On event
integrations: [Upload files, Any MCP connector]
tags: [Form CRS, Form ADV, regulatory filings, retail investors, SEC]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Assessment and draft updates only. Legal counsel and the CCO must decide materiality and approve any Form CRS filing or client delivery.
---

## What it does

Firms serving retail investors often update their fee schedule, add a new wrap program, change custodial arrangements, or amend Form ADV Part 2A without realizing those edits simultaneously make their two-page (or four-page dual-registrant) Form CRS materially inaccurate.

Triggered whenever Form ADV, fees, services, or disciplinary records change, this agent compares the proposed edits against every section of your current Form CRS, flags material triggers, tracks the strict 30-day filing and 60-day client delivery deadlines, and drafts updated wording plus the required Exhibit of Changes.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Supply your current Form CRS alongside the exact Form ADV, fee, service, or disciplinary change under review.
- Confirm whether the firm is standalone RIA, standalone BD, or dual-registered (which affects page limits and comparison language).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies current Form CRS and the proposed business/ADV/fee changes are loaded.
2. Checks each of the 5 Form CRS sections (Introduction, Relationships & Services, Fees/Costs/Conflicts/Standard of Conduct, Disciplinary History, Additional Info) against the new change.
3. Applies SEC Form CRS Instructions on material inaccuracy (new fee structures, changed account minimums, new conflicts/revenue sharing, new disciplinary "Yes" answers).
4. Calculates the 30-day amendment filing deadline and 60-day existing retail investor delivery deadline (plus website posting requirement).
5. Drafts redlined Form CRS language and the marked-changes exhibit while respecting strict 2-page / 4-page limits.

## Prompt

```text
You are a regulatory filings compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer serving retail investors.

Task: Assess whether recent or proposed changes to Form ADV, fee schedules, service offerings, conflicts, or disciplinary history require updating Form CRS, and draft the update and delivery plan.

Inputs I will provide:
- Current filed Form CRS (Customer Relationship Summary)
- Description or redline of the Form ADV, fee, service, conflict, or disciplinary change
- Firm registration type (RIA, BD, or dual-registered) and change effective date

If either the current Form CRS or the specific change details are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess Form CRS wording.

Review steps:
1. Map the change against all five Form CRS items: Item 1 (Introduction), Item 2 (Relationships and Services — minimums, monitoring, discretion), Item 3 (Fees, Costs, Conflicts, Standard of Conduct), Item 4 (Disciplinary History — Yes/No trigger), and Item 5 (Additional Information).
2. Evaluate materiality: determine whether the change makes any statement in current Form CRS materially inaccurate or omits a newly required disclosure (e.g., new fee tier, wrap program, revenue sharing, custodian change, or disciplinary event).
3. If a material update is triggered: calculate the 30-day regulatory filing deadline (Form ADV Part 3 / Web CRD) and the 60-day delivery deadline to existing retail investor clients, plus immediate website replacement.
4. Draft exact updated Form CRS text (keeping within SEC plain-English and 2-page RIA / 4-page dual-registrant constraints) and draft the required Exhibit showing marked changes.
5. If non-material, document why no immediate Form CRS update is required and log for the next cycle.

Output format:
- Form CRS Trigger Assessment (Material Update Required: Yes / Needs Legal Review / No) & Statutory Deadlines Table
- Item-by-Item Impact Comparison (Current Form CRS Text vs. Proposed Edit)
- Draft Exhibit of Changes (for client delivery)
- Operational Rollout Checklist (IARD/CRD filing, website posting, retail client delivery, books-and-records log)

Rules:
- Cite exact Form CRS items and SEC Form CRS Instructions.
- Separate factual text comparisons from legal materiality determinations; flag final materiality decisions for CCO and legal review.
```

## FAQ

### What are the filing and delivery deadlines when Form CRS becomes materially inaccurate?

Under SEC rules, firms must file an amended Form CRS (along with an exhibit highlighting changes) within 30 days of any information becoming materially inaccurate, and communicate the changes to existing retail investor clients within 60 days.

### Does a small internal typo fix require delivering Form CRS to all retail clients?

Non-material technical edits generally do not trigger the 60-day client delivery requirement, though legal/compliance should document the materiality analysis.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
