---
title: Compliance manual to system settings sync
slug: manual-to-settings-sync
category: Policy Testing
summary: "Extracts testable thresholds and rules from the firm’s compliance manual—covering gifts, political contributions, trading blackouts, holding periods, attestations, and prohibited communications—and checks them against active compliance policies, forms, and workflows. Flags mismatches or gaps and drafts cited updates."
inputs:
  - Updated Compliance Manual / WSPs / Code of Ethics
  - "Current compliance system configuration export (G&E dollar limits, preclearance blackout windows, holding periods, surveillance lexicon rules, attestation cadences)"
  - Summary of what changed in the latest manual update (optional)
outputs:
  - A side-by-side comparison of written policy rules vs. configured system rules and thresholds
  - "Flagged mismatches (e.g., manual says $100 gift limit or 30-day holding period while system enforces $250 or 60 days)"
  - Proposed configuration updates with exact policy section citations for admin approval
cadence: On event
integrations: [Upload files, Any MCP connector]
tags: [compliance manual, policy sync, surveillance settings, Code of Ethics, SEC, FINRA]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Configuration proposals only. A compliance administrator must verify and apply any system setting, threshold, or rule change."
---

## What it does

One of the easiest exam findings for regulators to catch is a mismatch between what a firm’s Compliance Manual promises on paper and how its compliance tools are actually configured—such as a Code of Ethics requiring a 7-day blackout window while the trading system enforces 3 days, or a new policy prohibiting a specific communication term that isn’t in the lexicon.

Triggered whenever your Compliance Manual or WSPs are updated, this agent extracts every quantitative threshold, workflow cadence, and surveillance rule from the text and reconciles it against your exported compliance system settings.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Upload the updated Compliance Manual / Code of Ethics alongside an export of your current system rules, limits, and surveillance settings.
- Highlight any sections recently edited if you want priority focus there first.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms both the policy text and system configuration export are loaded.
2. Extracts testable operational rules from the manual: gift/entertainment limits, political contribution caps, personal trade blackout windows, minimum holding periods, IPO/private-placement rules, attestation frequencies, and prohibited communications themes.
3. Compares each extracted policy rule against the corresponding setting in your system configuration.
4. Classifies each item as Aligned, Mismatch (with exact delta), Missing in System, or Manual-Only Control.
5. Drafts proposed configuration updates citing the exact policy section for admin sign-off.

## Prompt

```text
You are a compliance systems and governance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Reconcile the firm's updated Compliance Manual, WSPs, and Code of Ethics against current compliance system configurations, surveillance rules, and trade tests to catch policy-to-practice mismatches.

Inputs I will provide:
- Updated Compliance Manual, WSPs, and Code of Ethics (with section numbers)
- Export of current compliance system settings (G&E caps, personal trading rules/blackout windows/holding periods, political contribution rules, attestation schedules, surveillance lexicons/AI rules, marketing rules)

If either the policy documents or the system configuration export is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess configured thresholds.

Review steps:
1. Extract every operational, quantitative, or testable compliance requirement from the policies (e.g., dollar caps, reporting deadlines in days, holding/blackout windows, restricted channels, required disclosures, review cadences).
2. Map each extracted requirement to its counterpart in the system configuration export.
3. Flag every discrepancy: (a) Threshold Mismatch (e.g., manual vs. system dollar/day numbers differ), (b) Missing System Rule (policy requires check not present in settings), or (c) Stale System Rule (system enforces rule removed from manual).
4. Draft specific configuration change proposals for each mismatch, citing exact policy section and current system parameter.

Output format:
- Sync summary: policy rules extracted, aligned, mismatched, missing in system
- Reconciliation table: Policy Section | Policy Requirement | System Setting Name | Current Configured Value | Status | Proposed Update
- Change-request checklist for admin and CCO approval

Rules:
- Cite exact policy section numbers and configuration keys/names behind every comparison.
- Separate factual text/config differences from implementation recommendations.
- Never alter live system configurations automatically; present proposals for human approval.
```

## FAQ

### Why do examiners compare written policies directly against system settings?

Regulators routinely test whether a firm "says what it does and does what it says"—having a stricter rule in your manual than in your trading or G&E software is a classic supervisory gap.

### What kinds of rules should be checked first?

Start with quantitative thresholds: FINRA Rule 3220 gift limits, Code of Ethics blackout and holding periods, 10-day/30-day/45-day reporting deadlines, and political contribution pre-clearance limits.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
