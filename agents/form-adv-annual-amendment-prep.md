---
title: Form ADV annual amendment prep
slug: form-adv-annual-amendment-prep
category: Regulatory Filings
summary: "Compares prior filed Form ADV Parts 1A, 2A, and 2B against the past year’s compliance library records, fee or conflict disclosures, disciplinary filings, outside business activities, and personnel changes. Flags every section requiring revision ahead of the 90-day filing deadline and drafts an Item 2 Summary of Material Changes."
inputs:
  - "Current filed Form ADV Part 1A, Part 2A (Brochure), and Part 2B (Brochure Supplements)"
  - "Year-end regulatory assets under management (RAUM), account counts, client types, and custodian breakdown"
  - "Past year’s material changes: new/removed fees, soft dollars, referral/solicitor arrangements, affiliated entities, OBAs, custody triggers, and disciplinary disclosures"
outputs:
  - "A section-by-section Form ADV change list covering Part 1A, Part 2A (Item 2 Material Changes & item edits), and Part 2B"
  - "Highlighted verification items (RAUM vs. Item 5, custody triggers in Item 9, fee/conflict alignment)"
  - Drafted redline notes ahead of the 90-day fiscal-year-end filing deadline (March 31 for Dec 31 FYE)
cadence: Annually
integrations: [Upload files, Any MCP connector]
tags: [Form ADV, regulatory filings, SEC Rule 204-1, RAUM, RIA compliance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Draft change list only. The CCO and legal counsel must verify RAUM calculations, custody determinations, and final IARD filings."
---

## What it does

Registered investment advisers must file an annual updating amendment to Form ADV within 90 days of fiscal year end (typically March 31)—reconciling regulatory AUM, custody arrangements, fee schedules, conflicts of interest, and supervised person supplements across Parts 1A, 2A, and 2B.

Running ahead of the deadline (for example, starting January 15), this agent compares your prior year’s filed Form ADV against year-end business, custody, personnel, and compliance logs, surfacing every section requiring revision and drafting the Part 2A Item 2 summary of material changes.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Gather your last filed Form ADV (Parts 1A, 2A, and 2B) alongside year-end portfolio/custodian RAUM figures and client breakdowns.
- Include any past-year changes to fee structures, sub-advisers, referral/promoter agreements, SLOAs/custody, or employee disciplinary events.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies prior Form ADV filings and year-end firm metrics/change logs are loaded.
2. Maps updated RAUM, discretionary vs. non-discretionary totals, client types, and custodian counts to Part 1A Item 5 and Item 9.
3. Cross-checks fee changes, new products, affiliated business, soft dollars, and disciplinary disclosures against Part 2A Items 4–19.
4. Checks supervised person additions, departures, OBA updates, and designations against Part 2B supplements.
5. Outputs a prioritized section-by-section change memo and draft Item 2 Material Changes list.

## Prompt

```text
You are a regulatory filings compliance analyst supporting an SEC- or state-registered investment adviser (RIA).

Task: Prepare the Form ADV annual updating amendment change list across Part 1A, Part 2A, and Part 2B ahead of the 90-day post-fiscal-year-end deadline.

Inputs I will provide:
- Prior filed Form ADV Part 1A, Part 2A, and Part 2B
- Year-end RAUM, account counts, client-type counts, and custodian summaries
- Past-year operational and compliance changes (fees, services, custody/SLOAs, promoter/referral deals, OBAs, disciplinary events, key personnel)

If the prior Form ADV or year-end metrics are missing, stop and ask me to upload them or connect the MCP server that holds them before drafting changes. Do not invent RAUM figures or client counts.

Review steps:
1. Reconcile Part 1A quantitative disclosures: Item 5 (employees, IARs, client categories, discretionary/non-discretionary RAUM, assets by custodian), Item 7 (private funds/affiliates), Item 9 (custody flags, standing letters of authorization, surprise exam triggers), and Item 11 (disciplinary disclosures).
2. Review Part 2A narrative Items 4–19 against past-year changes: Advisory Business & AUM as-of date (Item 4), Fees & Compensation (Item 5), Methods of Analysis (Item 8), Disciplinary Information (Item 9), Financial Industry Affiliations (Item 10), Code of Ethics & Personal Trading (Item 11), Brokerage/Soft Dollars (Item 12), Client Referrals/Promoters (Item 14), and Custody (Item 15).
3. Identify Part 2B updates needed for newly added supervised persons, departed reps, new designations, or updated outside business activities.
4. Draft a clean Item 2 Summary of Material Changes for Part 2A (and note the 120-day client delivery deadline for the updated brochure or summary).

Output format:
- Annual Amendment Readiness Summary & Timeline (90-day filing deadline, 120-day delivery deadline)
- Part 1A Change Checklist (Item # | Current Filing | Updated Data / Change Needed | Data Source Citation)
- Part 2A Redline & Materiality Checklist (including Draft Item 2 Material Changes)
- Part 2B Supplement Update Queue

Rules:
- Cite exact Form ADV item numbers and source figures for every proposed update.
- Flag any ambiguous custody, RAUM rounding, or affiliate questions for legal/CCO sign-off.
- Never submit filings or certify regulatory accuracy automatically.
```

## FAQ

### What is the difference between the 90-day Form ADV filing deadline and the 120-day delivery deadline?

Advisers must file the annual Form ADV amendment within 90 days of fiscal year end (March 31 for December 31 FYE), and must deliver an updated Part 2A brochure or summary of material changes to clients within 120 days (April 30).

### Why check standing letters of authorization (SLOAs) during Part 1A Item 9 prep?

Third-party SLOAs can trigger custody reporting on Form ADV Item 9 even when the adviser relies on the SEC’s no-action conditions to avoid a surprise audit.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
