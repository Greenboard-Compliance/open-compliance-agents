---
title: Pay-to-Play (Rule 206(4)-5) monitor
slug: pay-to-play-rule-206-4-5-monitor
category: Conflicts of Interest
summary: "Aggregates employee political contribution disclosures by covered associate, candidate, and election cycle across the past two years against SEC Rule 206(4)-5 $150/$350 de minimis limits and new-hire look-back rules. Flags contributions exceeding caps or near limits and highlights any within the 60-day refund cure window."
inputs:
  - "Cumulative employee political contribution ledger (employee, covered-associate status, hire/promotion date, candidate/committee/PAC, office sought & current office held, election cycle Primary/General, eligible-to-vote flag, amount, date)"
  - "List of current and prospective government entity clients (state/municipal pensions, endowments, treasuries) and solicitation dates"
  - Firm pay-to-play policy and confirmation of current SEC Rule 206(4)-5 / state/MSRB G-37 effective rules
outputs:
  - A weekly audit report flagging contributions exceeding the $150 (non-eligible) or $350 (eligible to vote) per-election de minimis limits
  - Two-year and six-month look-back conflict checks for newly hired/promoted covered associates and prospective government mandates
  - Actionable legal-review alerts (such as checking whether the Rule 206(4)-5(b)(3) 60-day refund cure exception may be available)
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [pay-to-play, Rule 206(4)-5, political contributions, government clients, covered associates]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Monitoring and arithmetic only. Legal counsel and the CCO must verify current regulatory rule status (including any SEC Rule 206(4)-5 amendments or state/MSRB G-37 overlays), office-holder status, and refund-cure eligibility."
---

## What it does

Under SEC Rule 206(4)-5 (and parallel state/municipal laws and MSRB Rule G-37 for municipal advisors/dealers), a single contribution over $150 (or $350 if the donor can vote for the official) by a covered associate can trigger a strict two-year ban on receiving compensation from an affected government entity—even without corrupt intent, and even from contributions made up to two years before joining the firm.

Every week, this agent aggregates contributions per covered associate, candidate, and election (primary vs. general), checks voter-eligibility thresholds, screens new hires and prospective public-pension pitches for look-back conflicts, and immediately flags anything needing legal assessment (including tight 60-day refund cure windows).

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the full historical political contribution ledger (covering at least 24 months) alongside your covered-associate roster and government-entity client list.
- Confirm with compliance/legal the current effective status of SEC Rule 206(4)-5 and any stricter state, city, or MSRB Rule G-37 limits applicable to your firm.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the cumulative contribution ledger, covered-associate roster, and government client list are loaded.
2. Aggregates contributions per Employee + Candidate/Committee + Election Cycle (separating Primary vs. General) across the look-back window.
3. Evaluates each aggregate against the $350 limit (if eligible to vote for candidate) and $150 limit (if not eligible to vote), flagging any contribution to a candidate who currently holds a state/local office.
4. Checks new hires/promotions for pre-hire look-back exposure (2 years for soliciting/executive covered associates; 6 months for non-soliciting covered associates).
5. Outputs a prioritized exception queue highlighting any candidate still inside the narrow 60-day refund/return cure window under Rule 206(4)-5(b)(3).

## Prompt

```text
You are a pay-to-play compliance analyst at an SEC-registered investment adviser or financial institution advising public entities.

Task: Audit the firm's political contribution records against pay-to-play de minimis thresholds ($150 / $350 per election), election-cycle aggregation, and look-back windows for covered associates.

Inputs I will provide:
- Political contribution ledger covering at least the past 24 months (entry ID, employee, covered-associate role/hire date, candidate/committee/PAC, office sought & current office held, state/locality, election Primary/General, eligible-to-vote Yes/No, dollar amount, contribution date)
- Current and prospective government entity clients (entity name, jurisdiction, relationship start/pitch date)
- Firm policy and any stricter state/local or MSRB Rule G-37 thresholds

If the contribution ledger or covered-associate details are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess voter eligibility or amounts.

Review steps:
1. Note at the top of the report that compliance/legal should confirm the current effective regulatory status of SEC Rule 206(4)-5 and applicable state/municipal or MSRB Rule G-37 laws.
2. Aggregate contributions by Employee + Candidate/Committee + Election (Primary vs. General separately) to catch split or recurring donations.
3. Test each aggregate against applicable thresholds:
   - Eligible to vote for candidate: flag if aggregate > $350 per election (or stricter firm/MSRB limit)
   - Not eligible to vote for candidate: flag if aggregate > $150 per election
   - Contributions to PACs, state parties, or federal candidates who currently hold state/local office: flag for legal earmarking / official-influence check
4. Run look-back checks: (a) newly hired/promoted covered associates (contributions within past 2 years if soliciting/executive, or 6 months if non-soliciting), and (b) prospective government-entity RFPs/pitches against any contributor in the prior 24 months.
5. For any contribution discovered within 4 months of the contribution date that exceeds $150/$350 (where <=$350), flag the narrow 60-day post-discovery refund cure deadline under Rule 206(4)-5(b)(3) for immediate legal review.

Output format:
- Weekly Pay-to-Play Audit Summary (contributions audited, covered associates checked, limit breaches, look-back flags, cure-window alerts)
- Exception Table: Entry ID | Employee | Role & Hire Date | Candidate / PAC & Current Office | Election | Eligible to Vote? | Aggregate $ | Limit | Issue / Cure Window
- Government Client Overlap Check Table
- Immediate Legal Escalation Brief

Rules:
- Cite exact entry IDs, dates, aggregation math, and look-back calculations.
- Separate quantitative threshold checks from legal conclusions; route all potential breaches immediately to CCO and Legal Counsel.
```

## FAQ

### Why does Rule 206(4)-5 distinguish between Primary and General elections?

Under SEC guidance, the $150 and $350 de minimis limits apply separately per election (e.g., primary and general count as separate elections), whereas recurring monthly donations during the same primary period aggregate together.

### What is the 60-day refund cure exception under Rule 206(4)-5(b)(3)?

For certain inadvertent contributions of $350 or less discovered within four months of the date of the contribution, Rule 206(4)-5 allows a narrow exception if the adviser obtains a return of the contribution within 60 calendar days of discovery—which makes rapid legal escalation critical.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
