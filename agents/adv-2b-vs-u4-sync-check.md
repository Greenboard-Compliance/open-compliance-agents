---
title: Form ADV Part 2B vs. Form U4 sync check
slug: adv-2b-vs-u4-sync-check
category: Regulatory Filings
summary: "Compares each supervised person’s Form ADV Part 2B brochure supplement against their latest Form U4/CRD record across education, exams, disciplinary disclosures, outside business activities, employment history, and supervisor details. Flags mismatches or missing supplements and drafts redlines for the stale document."
inputs:
  - Form ADV Part 2B brochure supplements for each supervised person
  - Latest Form U4 / CRD snapshots for the same individuals
  - "Approved OBA register and professional designation list (optional, as tie-breaker)"
outputs:
  - A person-by-person discrepancy report listing every mismatched field between Form ADV Part 2B and Form U4
  - Analysis of which document appears out of date based on effective dates and supporting records
  - Drafted Form ADV Part 2B redlines or Form U4 amendment notes for compliance review
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [Form ADV 2B, Form U4, CRD, registration, OBAs, supervised persons]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Comparison and drafting only. Compliance must verify authoritative facts with the representative before amending Form U4 or Form ADV Part 2B.
---

## What it does

SEC examiners love comparing Form ADV Part 2B brochure supplements directly against Form U4/CRD filings—because reps update an outside business activity or pass an exam on U4 and nobody updates their 2B PDF, or vice versa.

Every week, this agent performs a field-by-field comparison between each supervised person’s Form ADV Part 2B and their latest Form U4 across disciplinary disclosures, 10-year employment history, outside business activities, education, professional designations, and exams, flagging every mismatch with draft edits.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export current Form ADV Part 2B supplements and latest Form U4/CRD records for all supervised persons.
- Include your approved OBA/designation log if available to help identify which filing is stale.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms both Form ADV Part 2B supplements and Form U4 records are loaded for the same supervised persons.
2. Compares five core areas per person: (1) Item 2 Education/Designations/Exams, (2) Item 3 Disciplinary Information vs. U4 Item 14, (3) Item 4 Other Business Activities vs. U4 Item 13, (4) Employment dates/titles, and (5) Supervisor contact details (Item 6).
3. Identifies missing supervised persons (in one system/roster but lacking a 2B or U4).
4. Determines which document appears out of date using filing timestamps and any OBA/HR tie-breakers.
5. Outputs a clean mismatch table and drafted redlines for the stale document.

## Prompt

```text
You are a registration and regulatory filings compliance analyst at an SEC-registered investment adviser or dual-registered firm.

Task: Compare each supervised person's Form ADV Part 2B brochure supplement against their latest Form U4 / CRD record to identify inconsistencies across disciplinary disclosures, employment history, OBAs, education, and exams.

Inputs I will provide:
- Form ADV Part 2B brochure supplements (per supervised person)
- Latest Form U4 / CRD records (for the same individuals)
- Internal OBA / HR / designation approvals (optional tie-breaker)

If either Form ADV Part 2B supplements or Form U4 records are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess field values.

Review steps:
1. Match each supervised person across Form ADV Part 2B and Form U4 (flag anyone present in one set but missing from the other).
2. Compare five domains line by line:
   - Disciplinary Information (ADV 2B Item 3 vs. U4 Item 14 / DRPs) — HIGHEST PRIORITY
   - Outside Business Activities (ADV 2B Item 4 vs. U4 Item 13: entity name, role, investment-related flag, hours/compensation materiality)
   - Employment & Business Background (5-year/10-year employer names, titles, start/end dates)
   - Educational Background, Designations & Exams (degrees, CFP/CFA/CPA, Series 65/66/7)
   - Legal Name, CRD #, and Supervisor Details (ADV 2B Item 6)
3. For every discrepancy, cite exact wording from both documents and indicate which record appears newer or requires verification.
4. Draft suggested redline edits for the out-of-date document (2B update or U4 amendment note).

Output format:
- Weekly Sync Summary: supervised persons compared, fully aligned count, mismatched count, High-priority disciplinary/OBA mismatches
- Discrepancy Table: Supervised Person & CRD # | Field/Item | ADV Part 2B Text | Form U4 Text | Likely Out-of-Date Filing | Priority | Draft Fix
- Missing Supplement / Missing U4 Coverage List

Rules:
- Quote exact text and item numbers from both ADV 2B and U4.
- Never file amendments or distribute updated 2B supplements automatically; present drafts for compliance and rep verification.
```

## FAQ

### Do all Form U4 OBAs have to appear on Form ADV Part 2B Item 4?

Form ADV Part 2B Item 4 requires disclosing investment-related businesses or any non-investment-related business that provides a substantial source of income or involves a substantial amount of time (while Form U4 Item 13 requires disclosing virtually all outside businesses). Compliance should verify materiality consistently across both.

### What if Form U4 shows a newly reported customer complaint or regulatory matter?

Flag it immediately—disciplinary disclosures in ADV Part 2B Item 3 can be material changes requiring prompt supplement updates and delivery.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
