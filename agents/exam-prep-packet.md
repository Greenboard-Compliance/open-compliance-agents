---
title: Exam request packet builder
slug: exam-prep-packet
category: Policy Testing
summary: "Parses every numbered item, date range, and format specification in an SEC or FINRA examination request letter and maps it against the firm’s available policies, logs, filings, and reports. Flags missing, partial, or privilege-sensitive items and builds a day-one production tracker and cover memo."
inputs:
  - The SEC or FINRA examination document request letter (numbered items)
  - "Inventory or folder index of your firm’s policies, compliance logs, reports, filings, and prior exam responses"
  - Exam period start and end dates
outputs:
  - A numbered production tracker mapping each regulatory request item to the exact internal documents that answer it
  - "A day-one gap list of request items with missing, partial, or unverified supporting documents"
  - A structured draft cover memo and production index ready for CCO and legal review
cadence: On demand
integrations: [Upload files, Any MCP connector]
tags: [SEC exam, FINRA exam, document request, production index, books and records]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Production planning and drafting only. Legal counsel and the CCO must review every document for responsiveness, privilege, and accuracy before producing to regulators."
---

## What it does

An SEC or FINRA initial exam letter arrives with 40 to 90 numbered document requests and a tight turnaround window. Half the battle is immediately figuring out which requests are already sitting cleanly in your compliance folders and which ones require custom data pulls or explanations.

This agent parses the regulator’s entire request list item by item, maps each numbered request against your policy and evidence inventory, flags missing or partial items on day one with suggested owners, and drafts a clean production index and cover letter outline.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Upload the exam request list (with exact item numbers) and an index or folder listing of your available compliance policies, logs, and filings.
- Note the production due date and any privilege/counsel instructions.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the regulator’s request list and your document inventory are loaded.
2. Parses every numbered item and sub-item in the exam letter (preserving exact numbering, date scope, and format specs like Excel/CSV).
3. Matches each item against your available documents and classifies readiness: Ready, Needs Data Pull / Period Filtering, Partial, or Missing / N/A.
4. Highlights formatting requirements (e.g., trade blotters in Excel with specific columns) and sensitive items requiring legal review.
5. Outputs a complete day-one exam tracker and draft production cover memo.

## Prompt

```text
You are an exam-response compliance coordinator supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Map every numbered item in an SEC or FINRA document request letter to the firm's available records, identify day-one evidence gaps, and draft a production index and cover memo outline.

Inputs I will provide:
- Regulator's document request list (with item numbers, sub-items, and exam period)
- Inventory or listing of firm policies, compliance logs, filings, reports, and prior exam materials
- Production due date (optional)

If the document request list or document inventory is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not invent document filenames.

Review steps:
1. Parse every numbered request and sub-request verbatim by item number, noting exact date range and any format requirement (e.g., Excel/CSV trade blotter, PDF policies).
2. Match each request item against the firm's available records and classify status:
   - Ready: Complete responsive document(s) identified for the full exam period
   - Needs Pull / Formatting: Underlying system exists, but export/date-filtering is needed
   - Partial: Covers part of the period or only some sub-items
   - Missing / Verify N/A: No matching document found (note if likely Not Applicable to firm business model vs. true gap)
3. Flag items involving legal sensitivity, privilege screening, or narrative explanations (e.g., "list all compliance violations or deficiencies").
4. Draft a structured Production Index (Request # -> Bates/File Name) and a polite, factual Draft Cover Memo outline for CCO and outside counsel review.

Output format:
- Day-One Exam Readiness Summary (total items, Ready, Needs Pull, Partial, Missing/N/A)
- Item-by-Item Production Tracker: Request # | Summary & Date Scope | Format Required | Matched Documents | Readiness Status | Action Needed / Owner
- Gap & Narrative-Response Queue
- Draft Cover Memo & Production Index Outline

Rules:
- Preserve the regulator's exact item numbers and sub-item labels.
- Never alter records or mark an item Ready unless the matching document covers the requested exam period.
- All productions and cover memos require CCO and legal counsel approval before submission.
```

## FAQ

### How should "Not Applicable" items in an exam request letter be handled?

Flag them clearly for CCO/counsel confirmation so the production cover letter explicitly states why the firm has no responsive records (for example, "The firm does not sponsor or manage private funds").

### Why check file-format instructions like Excel/CSV on day one?

SEC exam teams frequently reject PDF printouts of trade blotters or client lists when the request letter specified machine-readable Excel or CSV format—catching that early saves rework.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
