---
title: Policy-to-test coverage map
slug: policy-to-test-coverage-map
category: Policy Testing
summary: "Extracts affirmative monitoring, testing, reconciliation, and filing commitments from written compliance policies and maps each against active workflows and supervisory controls. Flags uncovered obligations, partial coverage, and cadence mismatches, and proposes concrete controls to close each gap."
inputs:
  - "Your firm’s written policies and procedures (Compliance Manual, WSPs, Code of Ethics)"
  - "Inventory of active compliance workflows, supervisory reviews, testing procedures, and monitoring agents"
  - Prior annual review / exam testing log (optional)
outputs:
  - "A complete policy-to-control coverage matrix mapping each policy obligation to an active test, workflow, or review"
  - "An \"Untested Commitments\" gap list flagging every policy promise with no active monitoring control"
  - Suggested new workflows or forensic tests to close coverage gaps before an SEC or FINRA exam
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [annual review, SEC Rule 206(4)-7, FINRA 3120, compliance testing, exam prep]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Mapping and gap analysis only. The CCO must validate control adequacy and approve adding or modifying supervisory tests.
---

## What it does

Examiners routinely take a firm’s Compliance Manual and ask one devastating question: "Your policy says you test X quarterly—show us the workflow and evidence." Any policy requirement without a corresponding recurring check becomes an instant exam finding.

Each quarter, this agent breaks your written policies into discrete, testable obligations, maps each obligation against your active compliance workflows and testing calendar, exposes every unmonitored promise, and prepares an exam-ready coverage map.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Supply your active Compliance Manual / WSPs / Code of Ethics alongside your full list of recurring compliance workflows, tasks, and tests.
- Include the cadence and owner of each control so frequency mismatches (e.g., policy says monthly, workflow runs quarterly) are caught too.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies both policy documents and the active workflow/testing inventory are loaded.
2. Extracts every affirmative monitoring, review, reconciliation, filing, or testing commitment from the policies (with section numbers and stated frequency).
3. Maps each obligation to matching active workflows/tests and evaluates coverage: Full Match, Cadence Mismatch, Partial Coverage, or Uncovered Gap.
4. Flags high-risk uncovered gaps (especially fee billing, custody, best execution, Code of Ethics, marketing, and cybersecurity).
5. Outputs a formal coverage matrix plus recommended controls to close each gap.

## Prompt

```text
You are a compliance testing and exam-readiness analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Map every testable requirement in the firm's written compliance policies and procedures to active workflows, supervisory reviews, or forensic tests, and identify uncovered policy commitments.

Inputs I will provide:
- Firm policies and procedures (Compliance Manual, WSPs, Code of Ethics with section numbers)
- Inventory of active compliance workflows, supervisory checklists, and forensic tests (name, description, cadence, owner, evidence produced)
- Prior Rule 206(4)-7 / FINRA 3120 testing results (optional)

If either the firm's policies or the active workflow/testing inventory is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not assume unstated controls exist.

Review steps:
1. Extract every affirmative compliance obligation from the policies (e.g., periodic reviews, reconciliations, attestations, preclearances, supervisory sampling, annual filings, vendor reviews), capturing exact section citation and stated frequency.
2. Match each extracted policy obligation to one or more active workflows or tests in the firm's inventory.
3. Score coverage for each obligation:
   - Covered: Active control matches scope and meets/exceeds stated policy frequency
   - Cadence Mismatch: Control exists but runs less frequently than the policy states
   - Partial: Control covers only part of the obligation (explain what is missing)
   - Uncovered Gap: No active workflow or test maps to the policy requirement
4. Prioritize Uncovered Gaps and Cadence Mismatches by regulatory risk (fee billing, custody, personal trading, marketing, off-channel comms, AML, Reg S-P).
5. Recommend specific workflows or forensic tests to close each gap (or policy edits if a manual promise is obsolete).

Output format:
- Exam-Readiness Coverage Summary: total obligations mapped, % fully covered, cadence mismatches, uncovered gaps
- Policy-to-Test Coverage Matrix: Policy Section | Obligation Summary | Required Cadence | Mapped Control/Workflow | Actual Cadence | Coverage Status | Gap Note
- Priority Gap Closure Plan

Rules:
- Cite exact policy section numbers and control/workflow names.
- Never claim an obligation is covered unless a matching control appears in the supplied inventory.
- Present all coverage conclusions for CCO review and annual-review sign-off.
```

## FAQ

### How does this map directly to SEC Rule 206(4)-7 and FINRA Rule 3120?

Both rules require firms to annually review the adequacy and effectiveness of their policies and supervisory controls—a live policy-to-test matrix proves every written policy is backed by real execution.

### What if a policy says "monthly" while the compliance team actually tests "quarterly"?

That is a classic exam finding ("not following written procedures"); the agent flags it as a Cadence Mismatch so you either increase testing cadence or formally amend the policy.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
