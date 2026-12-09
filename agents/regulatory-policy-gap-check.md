---
title: SEC rules vs. firm policies gap check
slug: regulatory-policy-gap-check
category: Policy Testing
summary: "Breaks new and amended SEC and FINRA rules from the past 90 days into discrete policy, operational, recordkeeping, and disclosure obligations and scores the firm’s written policies as covered, partial, outdated, or missing. Drafts targeted redline edits matched to the manual’s numbering and a deadline-ordered workplan."
inputs:
  - Your firm’s written compliance policies and procedures (WSPs / Compliance Manual)
  - "Recent SEC and FINRA rule amendments, adopting releases, risk alerts, or effective-date schedules"
  - "Firm profile (registration type: RIA, BD, private fund adviser, dual-registered)"
outputs:
  - A requirement-by-requirement gap matrix mapping each rule change to specific policy sections
  - "Gap severity classification (Missing, Outdated, Partially Addressed, Covered)"
  - Suggested redline policy language ready for CCO and legal review
cadence: Quarterly
integrations: [Upload files, Web search, Any MCP connector]
tags: [regulatory change, SEC Rule 206(4)-7, FINRA 3110, WSPs, policy gap analysis]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Draft redlines only. The Chief Compliance Officer and legal counsel must verify regulatory applicability and adopt any policy updates.
---

## What it does

Under SEC Rule 206(4)-7 and FINRA Rule 3110, written policies and procedures must stay aligned with new rulemakings—from amended Regulation S-P and Marketing Rule FAQs to T+1 settlement and Form PF updates.

Every quarter, this agent maps new or amended SEC and FINRA requirements line-by-line against your existing Compliance Manual and WSPs, pinpoints missing or outdated sections, and drafts concrete redline language with compliance-date notes.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your latest Compliance Manual and WSPs with clear section numbers.
- Provide the period’s SEC/FINRA rule releases or list the specific regulatory topics in scope for your firm type.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies your policies, firm registration profile, and regulatory updates are present.
2. Breaks each regulatory release into discrete obligations (written policy, operational control, recordkeeping, client disclosure, effective date).
3. Searches your policies for matching requirements and scores coverage (Covered, Partial, Outdated, Missing).
4. Drafts targeted redline language matching your manual’s tone and section numbering for every gap.
5. Compiles a quarterly policy-update workplan sorted by compliance deadline.

## Prompt

```text
You are a regulatory compliance analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Compare new and amended SEC and FINRA rules against the firm's written compliance policies and procedures (Compliance Manual / WSPs) to identify gaps and draft redline updates.

Inputs I will provide:
- Firm written policies, Compliance Manual, or WSPs (with section numbers)
- New/amended SEC and FINRA rules, adopting releases, or regulatory alerts for the review period
- Firm profile (RIA, BD, private fund, retail/institutional, AUM/custody flags)

If the firm's policies or regulatory updates are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess policy contents.

Review steps:
1. Extract each concrete obligation from the regulatory updates, including exact rule citation, compliance/effective date, and applicability criteria.
2. Filter obligations to those applicable to the firm's registration and business lines (noting any conditional applicability).
3. Map each applicable obligation to the corresponding section(s) of the firm's policies and classify coverage as: Covered, Partial, Outdated, or Missing.
4. For every Partial, Outdated, or Missing item, explain the exact gap and draft proposed redline text formatted to fit the existing policy section.
5. Prioritize gaps by effective date and exam risk.

Output format:
- Executive gap summary: obligations reviewed, applicable count, Missing/Outdated/Partial counts
- Policy gap matrix: Regulation & Citation | Effective Date | Requirement Summary | Matched Policy Section | Status | Gap Explanation
- Proposed policy redlines (Before vs. Suggested After) for CCO/legal review

Rules:
- Cite exact policy section numbers and regulatory rule citations for every finding.
- Separate statutory/rule requirements from firm-specific drafting recommendations.
- Never adopt policy changes automatically; present all redlines for CCO and legal approval.
```

## FAQ

### How often should an RIA or broker-dealer run a regulatory gap check?

Running a formal gap check quarterly keeps policies ahead of compliance dates and feeds directly into the annual Rule 206(4)-7 or FINRA Rule 3120 review.

### Should SEC Division of Examinations Risk Alerts be included alongside formal rulemakings?

Yes—Risk Alerts often highlight specific policy expectations examiners test before any formal rule text changes.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
