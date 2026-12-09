---
title: Approved designation sync
slug: approved-designation-sync
category: Employee Monitoring
summary: "Matches employee designations and degrees (such as CFP, CFA, CPA, or ChFC) approved in the past 30 days against current employee profiles and Form ADV Part 2B disclosures. Flags missing credential verification proof or unsynced disclosures and drafts profile updates and Part 2B Item 2 additions for approval."
inputs:
  - "Newly approved professional designation, license, or degree requests since the last run (employee name, designation/degree, granting body, approval date, verification proof)"
  - "Current employee compliance profiles and Form ADV Part 2B Item 2 (Educational Background & Business Experience) text"
  - Firm designation policy (approved designations list and required Form ADV Part 2B standardized descriptions)
outputs:
  - A daily list of newly approved designations missing from employee compliance profiles or Form ADV Part 2B supplements
  - Pre-drafted standardized credential entries (including required minimum-qualification explanations for ADV Part 2B)
  - Admin confirmation queue and marketing/bio sync reminder
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [designations, Form ADV 2B, CFP, CFA, people and access, marketing review]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Draft updates only. A compliance administrator must verify credential documentation (active standing with the granting board) and approve profile or Form ADV Part 2B edits.
---

## What it does

When an advisor earns a CFP®, CFA®, CPA, or CIMA® and compliance approves the designation request, the credential often never makes it into the employee’s official compliance profile or Form ADV Part 2B brochure supplement—or gets added inconsistently without the SEC-expected explanation of minimum qualifications.

Every business day, this agent checks newly approved designation and degree requests against your employee compliance records and Form ADV Part 2B Item 2 text, flags anything missing, and drafts standardized profile updates ready for admin confirmation.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide recent approved designation requests alongside current employee compliance profiles / Form ADV Part 2B Item 2 entries.
- Include your firm’s standardized ADV Part 2B credential descriptions (minimum education/experience/exam prerequisites for CFP, CFA, etc.).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies approved designation requests and current employee profile / 2B records are loaded.
2. Matches each newly approved credential against the employee’s existing profile and Form ADV Part 2B text.
3. Checks whether verification proof (e.g., CFP Board lookup, CFA Institute certificate) and trademark usage rules were recorded.
4. Drafts standardized profile additions and Form ADV Part 2B Item 2 disclosure paragraphs (plus a reminder to update email signatures/LinkedIn only via marketing review).
5. Outputs a daily confirmation queue for admin approval.

## Prompt

```text
You are a compliance administration analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Reconcile newly approved employee professional designations and degrees against employee compliance profiles and Form ADV Part 2B records, and draft standardized additions for admin confirmation.

Inputs I will provide:
- Recently approved designation/degree requests (request ID, employee name, credential/degree, granting organization, issue/approval date, verification attachment)
- Current employee compliance profiles and Form ADV Part 2B Item 2 excerpts
- Firm approved-designations style guide (standard ADV Part 2B prerequisite blurbs, optional)

If either the approved designation requests or current employee profile records are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not fabricate credentials or verification dates.

Review steps:
1. Check each newly approved designation or degree against the employee's current compliance profile and Form ADV Part 2B supplement.
2. Flag any approved credential missing from the employee profile or Form ADV Part 2B (or listed with mismatched spelling/dates).
3. Verify whether standing/verification proof is noted and whether the credential is an accredited/permitted designation under firm policy and state senior-designation rules.
4. Draft the exact profile entry and standardized Form ADV Part 2B Item 2 blurb (noting education, exam, and experience prerequisites as expected by Form ADV Part 2B instructions).
5. Include a reminder that updating website bios, LinkedIn headlines, or email signatures still requires marketing review approval.

Output format:
- Daily Sync Summary: approved requests checked, already synced, missing from profile/2B
- Draft Additions Queue: Request ID | Employee | Credential | Missing From | Verification Proof | Proposed Profile Entry & ADV 2B Text

Rules:
- Cite exact request IDs and granting organizations.
- Never publish profile or Form ADV Part 2B edits automatically; present drafts for compliance admin approval.
```

## FAQ

### Why does Form ADV Part 2B require an explanation alongside designations like CFP® or CFA®?

Form ADV Part 2B Item 2 instructions require firms that list professional designations to provide a sufficient explanation of the minimum qualifications required for each designation so retail clients understand what it means.

### Does approving a designation automatically clear the advisor to put it on LinkedIn or business cards?

Usually no—updating public bios, email signatures, and business cards typically routes through marketing compliance review to verify trademark formatting and disclaimer rules.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
