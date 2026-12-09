---
title: Policy contradiction finder
slug: policy-contradiction-finder
category: Policy Testing
summary: "Compares rules, dollar limits, deadlines, approval roles, and definitions across the firm’s policies, manuals, and disclosures on core topics such as gifts, trading, OBAs, privacy, and complaints. Flags internal contradictions, ambiguities, and stale cross-references and drafts harmonized replacement language."
inputs:
  - "Your complete set of compliance policies, procedures, Code of Ethics, Form ADV Part 2A/2B, employee handbook, and marketing/social policies"
  - Priority list of which document serves as the firm’s authoritative baseline if conflicts arise (optional)
outputs:
  - A list of internal contradictions across documents with exact verbatim quotes and section citations from both sources
  - "Severity rating (Client-Facing Disclosure Conflict, Threshold/Deadline Conflict, Terminology/Role Mismatch)"
  - Suggested harmonized wording for each contradiction
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [policy governance, Form ADV, Code of Ethics, WSPs, SEC, FINRA]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Editorial and compliance analysis only. The CCO and legal counsel must decide which policy rule governs and approve harmonized edits.
---

## What it does

Over years of piecemeal edits, firms accumulate contradictory rules across separate documents—a $100 gift limit in the Code of Ethics vs. $250 in the Employee Handbook, a 5-day trade blackout in the Compliance Manual vs. 7 days in the Trading Policy, or fee descriptions in Form ADV Part 2A that clash with an onboarding memo.

This quarterly agent reads across your entire policy corpus simultaneously, extracts parallel rules, surfaces conflicting thresholds, definitions, roles, and timelines with side-by-side citations, and proposes clean harmonized edits.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Gather all active policy documents, manuals, Code of Ethics, and client brochures (ADV Part 2A/CRS) in one upload or connected folder.
- Indicate which document should generally prevail when resolving conflicts (e.g., Form ADV for client fee terms, Code of Ethics for personal trading).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies multiple policy/disclosure documents are loaded (requires at least two to compare across documents, or inspects internally within a multi-section manual).
2. Indexes key compliance topics across documents: gifts & entertainment, personal trading, outside business activities, political contributions, off-channel comms, privacy/Reg S-P, complaints, fees/conflicts, and record retention.
3. Compares numbers, deadlines, approval roles, prohibited vs. permitted behaviors, and definitions side by side.
4. Flags contradictions, ambiguities, and stale cross-references (e.g., pointing to a deleted section or former CCO title).
5. Outputs a side-by-side contradiction table with harmonized replacement language.

## Prompt

```text
You are a senior compliance policy editor supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Read across all firm compliance policies, procedures, Code of Ethics, and client disclosures to identify internal contradictions, conflicting thresholds, and broken cross-references.

Inputs I will provide:
- Firm policy corpus (Compliance Manual, WSPs, Code of Ethics, Employee Handbook, Marketing Policy, Cybersecurity/Reg S-P Policy, Form ADV Part 2A / Form CRS)
- Authoritative precedence rules (optional)

If the policy documents are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess policy language.

Review steps:
1. Extract and group parallel rules across all supplied documents by domain: G&E limits, personal trading (blackouts, holding periods, reporting windows, exempt accounts), OBAs, political contributions, communications/off-channel rules, customer complaints, vendor diligence, fees/conflicts, and retention periods.
2. Compare extracted rules across documents for: (a) conflicting numbers/deadlines, (b) contradictory permissions/prohibitions, (c) conflicting approval authorities or titles, (d) Form ADV vs. internal manual inconsistencies, and (e) broken section references or legacy entity/system names.
3. Rank contradictions by exam and operational risk (High: client disclosure vs. practice/ADV conflict or statutory threshold conflict; Medium: internal workflow/title mismatch; Low: terminology inconsistency).
4. For every contradiction, quote both passages verbatim with document name and section number, and propose harmonized language.

Output format:
- Contradiction summary: documents inspected, total conflicts by severity
- Side-by-side conflict table: Topic | Severity | Document A (Citation & Quote) | Document B (Citation & Quote) | Nature of Conflict | Suggested Harmonized Wording
- Broken cross-reference and stale-title cleanup list

Rules:
- Quote both conflicting passages verbatim with exact document titles and section numbers.
- Separate factual textual conflicts from suggested drafting resolutions.
- Present all suggested edits for CCO and legal approval before modifying official policies.
```

## FAQ

### Why should Form ADV Part 2A be included alongside internal policies?

Examiners frequently compare internal manuals (such as fee billing, trade allocation, or personal trading policies) against Form ADV Part 2A disclosures; any mismatch can become both a books-and-records and disclosure issue.

### How can firms prevent future policy contradictions?

Keep quantitative thresholds in one authoritative schedule or table referenced by other policies rather than repeating dollar limits and day counts across five documents.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
