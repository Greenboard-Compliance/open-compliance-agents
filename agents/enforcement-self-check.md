---
title: Enforcement self-check
slug: enforcement-self-check
category: Policy Testing
summary: "Extracts testable control failures from SEC and FINRA enforcement orders published in the past 30 days and tests the firm’s policies, disclosures, filings, and compliance logs against the same fact patterns. Flags internal exceptions or documents clean \"no hits\" evidence in a formal self-check memo."
inputs:
  - Selected SEC or FINRA enforcement orders relevant to the firm (from the monthly summary or supplied releases)
  - "Corresponding internal firm data exports or testing logs (e.g., off-channel flags, G&E ledger, preclearance logs, fee billing samples, marketing approvals)"
outputs:
  - "A structured self-check memo per enforcement action: what regulators cited, exact internal test run, records examined, and findings"
  - "Explicit \"no hits\" documentation where internal controls passed"
  - Draft remediation tasks for any internal gaps or control weaknesses surfaced
cadence: Monthly
integrations: [Upload files, Any MCP connector]
tags: [enforcement, self-audit, SEC, FINRA, annual review, testing]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Testing aid only. The CCO must review any surfaced internal exceptions and decide remediation or legal escalation steps.
---

## What it does

Reading an SEC enforcement order is good; proving your firm ran the same check on its own data and fixed anything found—or documented clean results—is gold-standard compliance governance.

Each month after the enforcement summary, this agent translates key SEC and FINRA enforcement fact patterns into concrete tests against your firm’s uploaded records (for example, checking whether advisory fees matched Form ADV schedules, or whether off-channel waivers existed) and generates an exam-ready self-check memo.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Pick 1–3 relevant enforcement actions from the month and gather the corresponding internal firm logs or sample exports.
- If internal data for one case is sensitive or unavailable, focus on the cases where you can supply records.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Reads each target enforcement order and extracts the exact failure mechanism and testable red flags.
2. Checks which corresponding internal firm datasets are provided, asking clearly for any missing data needed to run the test.
3. Runs the test step-by-step against your firm’s records (e.g., fee calculation checks, missing disclosure checks, late filing checks, unlogged item checks).
4. Documents every tested sample/record, any exceptions found, and clean "no hits" confirmations.
5. Outputs a formal monthly self-check memo filed per action.

## Prompt

```text
You are a compliance testing analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Translate relevant SEC or FINRA enforcement actions into concrete internal self-checks against the firm's own records and produce an evidence memo per action.

Inputs I will provide:
- One or more SEC/FINRA enforcement actions (order summary, cited rules, failure pattern)
- Corresponding internal firm data/records to test against each pattern

If either the enforcement pattern or the internal data to test is missing, stop and ask me to upload the relevant internal dataset or connect the MCP server that holds it before running that test. Never fabricate test results or claim "no hits" for data you did not inspect.

Review steps:
1. For each enforcement action, distill the exact failure mechanism (e.g., unbilled fee breakpoints, missing hedge-clause edits, late Form PF/13F, undisclosed revenue sharing, unarchived texts, missed preclearance).
2. Define the exact internal test criteria, population/sample scope, and lookback window using the supplied firm data.
3. Execute the check over every supplied record and list all exceptions or anomalies with exact record IDs.
4. Where zero exceptions are found in the inspected records, record an explicit "No hits observed within tested scope" finding stating the population size and date range checked.
5. Draft proposed remediation or policy-hardening steps for any exception discovered.

Output format (one memo section per enforcement action):
- Action Header: Case Name, Release #, Date, Cited Rules
- What the Respondent Was Fined For (2–3 sentences)
- What We Tested Internally (datasets, date range, sample size, test logic)
- What We Found (Exceptions with Record IDs, OR explicit "No hits" statement with scope)
- Recommended Follow-Up (for CCO review)

Rules:
- Cite exact enforcement release numbers and exact internal record IDs.
- Distinguish clearly between tested records and untested areas where data was not provided.
- Present all findings for CCO review; never alter records or draw legal conclusions independently.
```

## FAQ

### Why document "no hits" results explicitly?

Examiners evaluate whether a compliance program performs proactive forensic testing under Rule 206(4)-7; a dated memo showing what you tested and that zero exceptions were found is strong proof of active testing.

### What if an internal exception mirrors a real enforcement order?

Escalate it promptly to the CCO and legal counsel so the firm can assess root cause, client remediation, and documentation.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
