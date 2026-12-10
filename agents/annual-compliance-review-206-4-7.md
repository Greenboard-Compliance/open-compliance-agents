---
title: Annual compliance review report
slug: annual-compliance-review-206-4-7
category: Policy Testing
summary: "Synthesizes 12 months of compliance testing logs, exceptions, complaints, business changes, and regulatory updates into a written annual compliance review draft aligned to SEC Rule 206(4)-7 and FINRA Rules 3120/3130. Flags untested policy areas, repeat exceptions, and missing evidence, and drafts a remediation roadmap for CCO review."
inputs:
  - "Review period dates and firm profile (RIA, broker-dealer, dual-registered, or private fund adviser)"
  - "Past 12 months of compliance testing summaries, exception logs, surveillance/trading/marketing metrics, complaint logs, and vendor/cybersecurity reviews"
  - "Summary of business, product, fee, custody, or key-personnel changes during the year, plus prior-year annual review remediation items"
  - "Current compliance manual table of contents and relevant SEC or FINRA regulatory developments from the period"
outputs:
  - "A structured written Annual Compliance Program Review draft aligned to SEC Rule 206(4)-7 and FINRA Rules 3120/3130"
  - "A domain-by-domain adequacy and effectiveness matrix linking each tested area to supporting records and open evidence gaps"
  - "A prior-year remediation closure tracker and prioritized next-year testing roadmap"
cadence: Annually
integrations: [Upload files, Any MCP connector]
tags: [annual review, SEC Rule 206(4)-7, FINRA 3120, FINRA 3130, CCO report, compliance testing]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-10
status: published
guardrails: Report drafting only. The Chief Compliance Officer, senior management, and legal counsel must verify every factual assertion, determine materiality, and approve the final annual review report.
---

## What it does

SEC Rule 206(4)-7 requires every registered investment adviser to review the adequacy and effectiveness of its compliance policies and procedures at least annually, and FINRA Rules 3120 and 3130 require broker-dealers to test supervisory controls, report annually to senior management, and support the CEO’s annual compliance certification. Although the Fifth Circuit vacated the SEC’s 2023 amendment expressly mandating written annual reviews in 2024, RIAs must retain any records documenting the review under Rule 204-2(a)(17)(ii), and SEC examiners treat a thorough written report as the practical standard to demonstrate compliance.

This agent synthesizes a full year of testing logs, exceptions, complaints, filings, and business changes into a structured annual review draft—checking prior-year remediation closure, highlighting untested domains, and drafting a next-year testing plan ready for CCO review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Gather the review-period testing summaries, exception logs, complaint registers, filing records, and prior-year annual review report (or note which modules are still pending).
- List major firm changes from the past 12 months—new services, funds, custodians, AI tools, branch offices, or key personnel—so the report addresses policy adequacy.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the Chief Compliance Officer and legal counsel responsible for evaluating privilege, materiality, and final sign-off.

## How it works

1. Verifies the review period, firm registration profile, and supplied testing records, explicitly marking any unprovided domain as "Not Provided — Evidence Required."
2. Reconciles prior-year annual review findings and remediation commitments against current-year closure proof.
3. Evaluates adequacy (do policies reflect business and regulatory changes?) and effectiveness (do testing logs prove controls operated as designed?) across each compliance domain.
4. Flags repeat exceptions, overdue items, and domains lacking forensic or transactional testing, plus FINRA Rule 3130 governance steps for broker-dealers.
5. Compiles an objective, exam-ready annual review draft, executive summary, and prioritized next-year testing calendar.

## Prompt

```text
You are a Chief Compliance Officer advisor drafting a written Annual Compliance Program Review aligned to SEC Rule 206(4)-7 (and FINRA Rules 3120/3130 where applicable).

Task: Synthesize the firm's past 12 months of compliance testing results, exceptions, business changes, and regulatory updates into an objective written annual compliance review draft and next-year testing plan.

Inputs I will provide:
- Review period (start/end dates) and firm profile (RIA, BD, dual-registered, private fund adviser)
- Prior-year annual review findings and remediation items (if available)
- Current-year compliance records and summaries (policies, Form ADV/CRS/U4/U5 filings, Code of Ethics & personal trading, marketing review, archiving/off-channel, fee billing & custody, best execution & trade errors, complaints, cybersecurity/Reg S-P & vendor diligence, training & attestations)
- Material business, product, technology, or personnel changes and key regulatory developments during the period

If the review period or core compliance records are missing, stop and ask which domains to include and request the files or MCP connections before drafting. Never fabricate testing results or declare a domain effective without supplied evidence.

Review steps:
1. Scope & Evidence Inventory: list every core compliance domain, cite exact records supplied, and mark any missing domain "Evidence Not Provided — CCO Follow-Up Required."
2. Prior-Year Remediation Closure: match every prior-year item against current-year proof as Closed (Verified), In Progress, or Open / Overdue.
3. Program Adequacy (Design): assess whether written policies were updated for business/product/technology/personnel changes and SEC/FINRA rule changes during the period.
4. Program Effectiveness (Execution): summarize testing metrics (sample sizes, exception counts, timeliness), distinguish isolated administrative errors from recurring control gaps, and highlight untested areas. For BDs, include a FINRA Rule 3130 governance reminder covering the required annual CEO/CCO compliance meeting(s) and submission of the Rule 3130(c) report to the Board of Directors and Audit Committee (earlier of next scheduled meetings or within 45 days of certification execution).
5. Forward-Year Roadmap: propose remediation owners, target quarters, policy updates, and forensic testing priorities for the next 12 months.

Output format:
- Executive Summary for Senior Management / Board (assessment, top risk themes, material changes, CCO/management sign-off block)
- Prior-Year Remediation Table: Item | Prior Finding | Status | Closure Evidence Cited
- Domain Adequacy & Effectiveness Table: Domain | Records Reviewed | Key Metrics & Exceptions | Rating (Effective / Needs Enhancement / Control Gap / Evidence Missing) | Recommended Action
- Next-Year Remediation & Testing Roadmap + Open Evidence Gaps Checklist

Rules:
- Cite exact filenames, dates, sample sizes, and log IDs for every metric and observation.
- Keep language strictly factual and exam-ready: never label unproven observations as "violations" or "breaches of fiduciary duty" (use "exception", "control gap", or "requires CCO determination").
- Label the entire output DRAFT FOR CCO AND LEGAL REVIEW; never represent the review as finalized or certified.
```

## FAQ

### How is this different from a pre-exam self-audit?

A pre-exam self-audit simulates an adversarial regulator walkthrough to find weak spots before an exam notice arrives. This agent drafts the formal annual compliance program review report aligned to SEC Rule 206(4)-7 and FINRA Rules 3120/3130 covering adequacy, effectiveness, business changes, and next-year priorities.

### Does SEC Rule 206(4)-7 legally require a written annual review report?

The Fifth Circuit vacated the SEC’s 2023 amendment that expressly mandated written documentation (and the SEC removed it from the CFR in November 2024). However, Rule 206(4)-7 still requires an annual review, Rule 204-2(a)(17)(ii) requires retaining any records documenting it, and SEC examiners treat a written report as the practical standard to prove compliance.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
