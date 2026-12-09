---
title: CRD change amendment check
slug: crd-change-amendment-check
category: Regulatory Filings
summary: "Inspects changes in registered representatives’ CRD and filing records from the past 30 days across disclosures, employment, OBAs, branches, residences, exams, and registrations against Form U4 and Form ADV Part 2B baselines. Flags reportable updates, calculates 30-day deadlines, and drafts proposed edits."
inputs:
  - "Recent FINRA CRD / IARD record changes or alert feed (rep name, CRD #, changed field, old value, new value, effective date)"
  - Current Form U4 and Form ADV Part 2B excerpts for affected reps
  - FINRA By-Laws Article V / Form U4 30-day amendment rules and Form ADV Part 2B materiality rules
outputs:
  - "A list of reps requiring a Form U4 amendment, Form ADV Part 2B amendment, or both, with exact changed fields and statutory deadlines"
  - "Assessment of whether any change is a statutory 30-day event or an immediate disclosure trigger (e.g., DRP / criminal / regulatory)"
  - Drafted amendment text (U4 field updates and/or ADV Part 2B redlines) for compliance and rep review
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [FINRA CRD, Form U4, Form ADV 2B, registration, amendments]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Drafting and deadline tracking only. Registration/compliance officers and the representative must verify facts and approve any Form U4 or ADV 2B filing.
---

## What it does

Registered representatives and IARs update residential addresses, outside business activities, professional designations, branch offices, or disclosure matters—or pass new exams—creating strict 30-day Form U4 amendment deadlines under FINRA rules and matching Form ADV Part 2B update duties.

Every business day, this agent inspects detected CRD/profile changes, determines whether Form U4, Form ADV Part 2B, or both need updating, calculates the exact statutory filing deadline, and drafts the amendment language for compliance review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Supply the CRD change alerts or HR/rep profile updates alongside current Form U4 / Part 2B records for affected reps.
- Confirm firm rules on whether ADV Part 2B updates require client delivery (for example, new disciplinary disclosures).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the CRD/rep change events and current U4/2B baseline fields are loaded.
2. Maps each change (address, employment/OBA, branch office, name, exam/registration, or DRP disclosure) to Form U4 items and Form ADV Part 2B items.
3. Identifies whether Form U4 alone, ADV Part 2B alone, or both require amendment.
4. Calculates the exact 30-day filing deadline from the event/knowledge date and flags urgent disclosure items (DRPs, regulatory inquiries, liens/judgments).
5. Drafts proposed U4 field updates and ADV Part 2B supplement edits for review.

## Prompt

```text
You are a registration and licensing compliance analyst at a FINRA-registered broker-dealer and/or SEC-registered investment adviser.

Task: Evaluate changes in representative CRD records or personnel profiles to determine whether Form U4, Form ADV Part 2B, or both require amendment, calculate filing deadlines, and draft the amendment language.

Inputs I will provide:
- CRD / IARD change records or rep profile updates (rep name, CRD #, changed field, prior value, new value, event/notice date)
- Current Form U4 and/or Form ADV Part 2B text for affected individuals
- As-of date (today's date)

If the CRD change details or rep records are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess CRD numbers or dates.

Review steps:
1. Classify each changed field: (a) Personal/Contact (name, residential address), (b) Office/Employment (branch address, title, employment history), (c) Outside Business Activities (Item 13 U4 / Item 4 2B), (d) Exams/Registrations/Designations, or (e) Disclosure Reporting (Item 14 U4 / Item 3 2B: customer complaints, regulatory actions, criminal, financial/liens/bankruptcies).
2. Determine required filings: Form U4 amendment, Form ADV Part 2B update, or both—and flag if a DRP disclosure in ADV Part 2B triggers material-change client delivery.
3. Calculate statutory filing deadline (generally 30 calendar days from learning of the facts giving rise to the U4 amendment; note any stricter state rules).
4. Draft exact proposed updates for Form U4 fields and redlined paragraphs for Form ADV Part 2B.

Output format:
- Daily Registration Amendment Summary (reps affected, U4-only, 2B-only, both, urgent DRPs)
- Amendment Action Table: Rep Name & CRD # | What Changed | Filings Required (U4 / 2B) | Statutory Deadline | Priority | Notes
- Draft Form U4 & Form ADV Part 2B Amendment Language (marked for compliance & rep verification)

Rules:
- Cite exact CRD/U4 item numbers and ADV Part 2B items for every finding.
- Separate factual record changes from legal materiality or DRP reportability judgments.
- Never submit Web CRD/IARD filings automatically.
```

## FAQ

### How long does a firm have to amend Form U4 after a reportable change?

Under FINRA By-Laws (Article V, Section 2(c)), firms must generally file a Form U4 amendment within 30 days of learning of the facts or circumstances giving rise to the amendment (with heightened urgency for statutory disqualification events).

### When does a Form U4 change also require updating Form ADV Part 2B?

Changes to disciplinary events (Item 3), outside business activities (Item 4), educational/designation credentials (Item 2), or supervision (Item 6) typically affect Form ADV Part 2B as well.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
