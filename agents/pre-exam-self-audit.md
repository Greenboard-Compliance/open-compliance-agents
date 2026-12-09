---
title: Pre-exam self-audit
slug: pre-exam-self-audit
category: Policy Testing
summary: "Simulates an SEC or FINRA examination walkthrough across the past 12 months of policies, filings, marketing approvals, communications archives, personal trading, complaints, workflows, and vendor diligence. Distinguishes substantive compliance gaps from missing documentation and produces a prioritized remediation memo."
inputs:
  - "Exam period scope (e.g., past 12–24 months) and firm profile (RIA, BD, private fund, retail/HNW)"
  - "Available compliance records and summaries (policy reviews, Form ADV/CRS, marketing approvals, complaint log, Rule 204A-1 trading/attestation logs, off-channel/archive reviews, vendor diligence, fee/billing test results, custody checks)"
  - Recent SEC Division of Examinations Risk Alerts or FINRA Annual Regulatory Oversight focus areas (optional)
outputs:
  - "A candid, examiner-style CCO pre-exam memo detailing likely findings, documentation gaps, and weak explanations across key exam modules"
  - Evidence-readiness table showing which standard request items are complete vs. missing or incomplete
  - Prioritized 30-day remediation action plan (Quick Fixes vs. Substantive Remediation)
cadence: On request
integrations: [Upload files, Any MCP connector]
tags: [SEC exam, FINRA exam, mock audit, self-audit, Rule 206(4)-7]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Internal self-assessment only. Legal counsel and the CCO must evaluate privilege considerations, materiality, and remediation priorities."
---

## What it does

When an SEC or FINRA exam notice lands with a 10-day production deadline, scrambling to discover missing attestation logs, stale policies, or undocumented fee reconciliations is too late.

Run on request (such as 30 days ahead of an expected sweep or annual review), this agent examines your compliance artifacts the way an examiner does—checking completeness across core SEC/FINRA focus areas, testing dates and signatures, hunting for missing evidence links, and delivering a prioritized CCO remediation memo.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Define the mock-exam lookback period (typically past 12 or 24 months) and gather your compliance summary logs, filings, and testing memos.
- Consider consulting outside counsel regarding legal privilege conventions before conducting and labeling formal mock-exam findings.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the exam lookback window, firm registration type, and uploaded compliance artifacts.
2. Evaluates core exam modules: (1) Governance & Annual Review, (2) Filings & Disclosures (ADV/CRS/U4/U5), (3) Marketing Rule & Website/Social, (4) Communications Archiving & Off-Channel, (5) Code of Ethics & Personal Trading, (6) Fees, Billing & Custody, (7) Customer Complaints, and (8) Cybersecurity/Reg S-P & Vendor Diligence.
3. Checks for missing signatures/dates, late deadlines (10-day IHR, 30-day quarterly reports, 120-day ADV delivery), unresolved overdue tasks, and missing evidence trails.
4. Distinguishes between genuine compliance gaps vs. documentation/filing gaps where work occurred but proof is missing.
5. Outputs a prioritized CCO readiness memo with concrete fixes.

## Prompt

```text
You are a former SEC/FINRA examiner acting as an internal pre-exam compliance auditor.

Task: Conduct a rigorous pre-exam self-audit across the firm's supplied compliance records for the target exam period and deliver an examiner-style readiness memo for the CCO.

Inputs I will provide:
- Exam lookback period and firm profile (RIA / BD / private fund / dual-registered)
- Compliance records and summaries across key modules (annual review, policies, Form ADV/CRS, marketing logs, archive/complaint logs, Code of Ethics/personal trading, fee billing/custody, Reg S-P/vendor diligence)

If the exam period or any compliance artifacts are missing, ask which modules you should inspect and request the corresponding files or MCP connections before evaluating those modules. Never fabricate findings or claim a module passed if no records were provided.

Review steps:
1. Inventory every core exam module against supplied records, explicitly marking modules with no provided data as "Not Inspected — Records Needed."
2. For each inspected module, test like an examiner:
   - Completeness & Timeliness (10-day IHRs, 30-day quarterly reports/U4/U5, 90/120-day Form ADV, annual policy review <=12 months)
   - Written Policy vs. Execution Alignment (do logs prove every written rule was followed?)
   - Substantiation & Sign-Offs (are reviewer names, dates, and rationales documented on exceptions, complaints, and marketing approvals?)
   - High-Priority Regulatory Focus Areas (Rule 206(4)-1 Marketing, off-channel communications, fee calculation accuracy, custody/SLOAs, Reg S-P, Code of Ethics)
3. Categorize every finding: Critical (likely deficiency letter item), Moderate (documentation/control tightening needed), or Observation (best-practice polish).
4. Build a prioritized 30-day remediation sprint distinguishing immediate documentation fixes from longer operational/legal remediations.

Output format:
- CCO Pre-Exam Executive Summary & Overall Readiness Snapshot
- Module-by-Module Exam Table: Module | Records Inspected | Status (Strong / Needs Attention / Gap / Not Inspected) | Key Findings
- Detailed Findings & Evidence Gaps (Finding | Examiner Question Likely Asked | Evidence Cited | Risk Level | Suggested Fix)
- 30-Day Remediation Action Plan

Rules:
- Cite exact filenames, dates, and record IDs for every finding.
- Separate factual record gaps from examiner-risk projections.
- Present strictly as an internal readiness draft for CCO and legal counsel review.
```

## FAQ

### What if we don’t have exports for every single module ready at once?

The agent audits the modules you provide and clearly marks any unprovided areas as "Not Inspected — Records Needed" so you can run module-by-module without false confidence.

### Should we involve legal counsel in pre-exam mock audits?

If you anticipate uncovering potential statutory violations or fee-billing errors, coordinate with compliance counsel upfront regarding remediation and documentation.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
