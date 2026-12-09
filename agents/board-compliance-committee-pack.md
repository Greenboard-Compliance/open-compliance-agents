---
title: Board and Compliance Committee pack
slug: board-compliance-committee-pack
category: Policy Testing
summary: "Aggregates compliance KPIs over the past 90 days across communications surveillance, attestations, marketing review, personal trading, complaints, workflows, and vendor risk. Highlights material risk trends, overdue items, and unresolved exceptions in an archive-ready Board and Compliance Committee briefing pack."
inputs:
  - "Period summary metrics or exports across compliance modules (communications flags, marketing volume/turnaround, attestations, personal trading exceptions, complaints, vendor risks, regulatory changes, open tasks)"
  - Prior period’s committee pack or baseline KPIs (for trend arrows)
  - Period covered (month or quarter) and any notable incidents/exams to highlight
outputs:
  - "An executive-ready Board / Compliance Committee briefing pack with KPI dashboard tables, QoQ trends, and key risk narratives"
  - "Highlights of closed remediations, open risks, and upcoming regulatory milestones"
  - Ready-to-export structured briefing suitable for saving as PDF or DOCX in your compliance library
cadence: Monthly or quarterly
integrations: [Upload files, Any MCP connector]
tags: [board reporting, compliance committee, KPIs, CCO report, annual review]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Executive drafting only. The Chief Compliance Officer must verify all figures, sign off on risk narratives, and approve distribution to the Board or Committee."
---

## What it does

Pulling together a crisp Board or Compliance Committee package every month or quarter means manually copying numbers out of six disconnected spreadsheets—surveillance queues, attestation completion, marketing turnaround, trading exceptions, vendor incidents, and regulatory updates.

This agent consolidates metrics across every compliance module into one cohesive executive pack with period-over-period trends, plain-English commentary on notable risks or incidents, upcoming regulatory deadlines, and clean tables ready to export to PDF or DOCX for the official committee record.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Gather period summary exports across the modules you report on (leave out any module not applicable to your firm).
- Include the previous period’s KPI summary if you want period-over-period comparisons.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the reporting period and supplied module datasets, noting clearly if any standard section lacks data.
2. Computes headline compliance KPIs (completion rates, turnaround times, open exceptions, resolved issues) and period-over-period deltas.
3. Synthesizes top 3–5 executive highlights and top 3–5 risks/watch items in board-appropriate plain English.
4. Formats structured sections covering Program Health, Surveillance & Complaints, Marketing & Advertising, Employee & Trading Compliance, Third-Party Risk, and Regulatory Horizon.
5. Produces a clean, archive-ready briefing document for CCO sign-off.

## Prompt

```text
You are a compliance reporting analyst preparing a Board or Compliance Committee briefing package for the Chief Compliance Officer.

Task: Consolidate compliance metrics, exceptions, and regulatory developments across all supplied modules into a clear, executive-ready monthly or quarterly Committee Pack.

Inputs I will provide:
- Period exports or KPI summaries across compliance areas (communications surveillance, customer complaints, marketing review, attestations, personal trading, OBAs/G&E, vendor risk, regulatory change, workflow SLAs)
- Prior period baseline KPIs (optional)
- Reporting period and notable CCO highlights/incidents

If no module data is provided at all, stop and ask me to upload the period summaries or connect the MCP servers that hold them before drafting. Never invent KPI numbers or percentages; mark any omitted module as "Data Not Provided for This Period."

Review steps:
1. Compile a 1-page Executive KPI Dashboard summarizing headline metrics across every supplied module (with period-over-period change where baseline data exists).
2. Write a concise CCO Executive Narrative: (a) Overall Program Posture, (b) Key Wins & Completed Remediations, and (c) Top Risks / Open Escalations Requiring Committee Attention.
3. Build structured module sections:
   - Communications Surveillance & Customer Complaints
   - Marketing & Advertising Review
   - Employee Compliance (Attestations, Personal Trading, G&E, OBAs)
   - Third-Party / Vendor Risk & Cybersecurity (Reg S-P)
   - Regulatory Change, Filings & Upcoming Deadlines (next 90 days)
4. Ensure every metric reconciles back to the supplied source exports and flag any unresolved overdue items transparently.

Output format:
- Document Title Page / Header (Firm, Committee, Period Covered, Prepared For / CCO Review Block)
- 1-Page Executive Dashboard & Key Highlights
- Module-by-Module KPI Tables & Commentary
- 90-Day Forward Regulatory & Filing Calendar

Rules:
- Cite exact figures and source exports; never extrapolate or round inconsistently.
- Keep tone objective, concise, and appropriate for Board/Executive leadership.
- Mark clearly as DRAFT FOR CCO REVIEW prior to committee distribution or permanent filing.
```

## FAQ

### What if our firm doesn’t use every module (e.g., no broker-dealer FINRA filings)?

Omit non-applicable modules from your inputs; the agent builds the pack around your actual regulatory scope and marks any unprovided areas transparently.

### How should the finished pack be stored?

Export the CCO-approved pack to PDF or DOCX and archive it with Committee meeting minutes under SEC Rule 204-2 / FINRA Rule 4511.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
