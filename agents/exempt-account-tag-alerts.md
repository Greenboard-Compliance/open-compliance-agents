---
title: Exempt account tag alerts
slug: exempt-account-tag-alerts
category: Trade Compliance
summary: "Reviews personal brokerage accounts tagged as exempt from reporting against SEC Rule 204A-1(b)(3) non-control criteria and firm Code of Ethics rules. Flags self-tagged accounts, missing discretionary management letters, or insufficient justifications, and drafts a compliance verification request."
inputs:
  - "Account exemption event (employee name, brokerage, masked account ID, exemption tag/reason, supporting documentation attached, who applied the tag, timestamp)"
  - Your firm’s Code of Ethics exemption policy (strict criteria for non-control / fully discretionary managed accounts under SEC Rule 204A-1(b)(3))
outputs:
  - "An immediate compliance alert detailing the employee, account, exemption category, and stated justification"
  - A verification checklist against SEC Rule 204A-1 / FINRA Rule 3210 standards (no direct or indirect influence/control)
  - Drafted employee confirmation request or reversal notice if documentation is missing
cadence: On event
integrations: [Upload files, Any MCP connector]
tags: [personal trading, exempt accounts, Rule 204A-1, FINRA 3210, discretionary accounts]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Alerting and verification prep only. Under SEC guidance, compliance—never the employee alone—must verify and approve non-control account exemptions."
---

## What it does

SEC Rule 204A-1(b)(3) provides a narrow reporting exemption only for accounts over which the access person has "no direct or indirect influence or control"—and SEC staff guidance warns firms against relying solely on unverified employee check-the-box certifications.

Whenever an account is tagged as exempt (e.g., third-party managed discretionary account, blind trust, or spouse-only 401(k)), this agent alerts compliance immediately, evaluates the stated justification and attached proof, and prepares the specific verification questions or follow-up steps required before granting exempt status.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide the account exemption change event along with any attached investment management agreement (IMA) or manager attestation.
- Include your firm’s policy on exempt accounts (for instance, whether annual re-certifications or periodic sample checks are required).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the exemption event details and Code of Ethics criteria are loaded.
2. Checks who applied the tag (self-tagged by employee vs. compliance admin) and whether a clear statutory reason and supporting document were provided.
3. Tests the justification against SEC Rule 204A-1(b)(3) and 2015 SEC Guidance Update criteria (can the employee suggest trades, select individual securities, or override the third-party manager?).
4. Flags missing evidence (e.g., missing signed IMA or discretionary manager letter) and assigns High priority if self-tagged.
5. Outputs a compliance review alert and a drafted verification request to the employee or third-party manager.

## Prompt

```text
You are a Code of Ethics compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Review an account exemption tag event against SEC Rule 204A-1(b)(3) and FINRA Rule 3210 standards and prepare compliance verification steps.

Inputs I will provide:
- Account exemption event (employee name, role, brokerage, masked account ID, exemption reason/category, who applied the tag, timestamp, attached documents or notes)
- Firm Code of Ethics exempt-account policy

If the event details or exemption reason are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess account details.

Review steps:
1. Inspect who applied the exemption tag (self-tagged employee vs. compliance officer) and verify whether a valid policy category applies (e.g., third-party discretionary account with no influence/control, open-end mutual-fund-only 401(k), or joint/household exclusion).
2. Check whether required supporting evidence is present (signed Investment Management Agreement confirming full discretion, manager written confirmation of no employee trade influence, or plan-menu restriction proof).
3. Apply SEC 2015 IM Guidance Update checks on "no direct or indirect influence or control": confirm the employee cannot suggest purchases/sales, direct specific trades, or consult on individual security allocations.
4. Recommend Approve (with annual re-certification date), Hold Pending Documentation, or Reverse Tag.
5. Draft a polite verification request to the employee (or third-party manager) specifying any missing documentation.

Output format:
- Exemption Review Alert: Employee | Brokerage & Masked Account | Tag/Reason | Applied By | Evidence Status | Recommendation
- Rule 204A-1 / FINRA 3210 Verification Checklist
- Draft follow-up request (if documentation or attestation is incomplete)

Rules:
- Cite exact event fields and policy sections.
- Separate factual event data from compliance approval recommendations.
- Never finalize an account exemption automatically; compliance sign-off is required.
```

## FAQ

### Why does the SEC scrutinize "no influence or control" exempt accounts?

In IM Guidance Update 2015-03, SEC staff emphasized that merely reading an employee’s self-certification is insufficient; firms should obtain evidence about the third-party manager’s authority and periodically sample or confirm that the employee did not direct trades.

### What if an employee tags a standard 401(k) account with a self-directed brokerage window?

If a retirement plan includes a self-directed brokerage link capable of trading individual stocks or ETFs, it generally cannot be exempted as a mutual-fund-only plan.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
