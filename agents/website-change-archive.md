---
title: Live website drift check
slug: website-change-archive
category: Marketing Review
summary: "Compares live public website pages against approved marketing submissions and prior archived snapshots from the past 30 days to isolate copy, numeric, disclosure, and link changes. Flags unapproved drift—especially performance claims, testimonials, or removed disclosures under SEC Rule 206(4)-1—and drafts review tickets."
inputs:
  - "The list of public firm URLs to monitor (homepage, product/strategy pages, team bios, disclosures, landing pages)"
  - Snapshots or exports of the last compliance-approved copy for each page
  - Current live page captures (or web/archive MCP access) plus recent marketing review approvals
outputs:
  - "A dated diff report showing exact added, edited, and deleted copy per URL"
  - "Flagged high-risk changes (new performance claims, testimonials, awards, removed disclosures, or modified fee language)"
  - Pre-filled marketing review submission packets for any unapproved changes
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [marketing review, SEC Rule 206(4)-1, FINRA 2210, website archive, books and records]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Detection and routing prep only. A compliance reviewer must determine whether each website change requires remediation, retraction, or formal approval."
---

## What it does

Marketing teams, CMS editors, and external agencies update public web pages frequently—sometimes introducing unapproved performance claims, client quotes, third-party rankings, or accidentally dropping required risk disclosures.

This agent compares current live firm pages against your last approved baseline, isolates meaningful text and disclosure changes from benign layout noise, cross-checks recent marketing approvals, and packages any unapproved drift into a dated diff report ready for Marketing Rule (Rule 206(4)-1) and FINRA Rule 2210 review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Maintain an up-to-date list of monitored firm URLs and their last approved text snapshots.
- Provide recent marketing approval tickets so authorized website updates can be distinguished from unapproved edits.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the baseline snapshots, current captures, and approval log are present before running.
2. Compares each URL line-by-line to isolate copy, numbers, charts, disclosures, links, and metadata changes.
3. Screens every detected change against SEC Rule 206(4)-1 (promissory language, performance, testimonials, ratings, substantiation) and FINRA Rule 2210.
4. Cross-references changes against approved marketing tickets to separate authorized updates from unapproved drift.
5. Outputs a dated books-and-records diff log and a draft review submission for each unapproved change.

## Prompt

```text
You are a marketing compliance analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Compare current live firm website pages against the last compliance-approved baseline to detect unapproved copy changes, new claims, or removed disclosures.

Inputs I will provide:
- Monitored URLs and last compliance-approved page snapshots
- Current live page text/captures
- Log of recent marketing review approvals (optional, to match authorized edits)

If either the approved baseline or current page captures are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess page contents.

Review steps:
1. Diff each monitored URL against its last approved snapshot and ignore purely cosmetic HTML/whitespace differences.
2. Classify each meaningful change: (a) new or altered performance figures/comparisons, (b) testimonials, endorsements, or third-party ratings, (c) promissory or superlative claims, (d) fee, service, or ADV-consistency changes, (e) removed, shortened, or relocated disclosures, or (f) routine non-material copy edits.
3. Cross-check changes against the marketing approval log to identify which edits have an approved ticket and which appear unapproved.
4. For unapproved or high-risk changes, cite exact before-and-after wording and note the relevant Rule 206(4)-1 or FINRA 2210 consideration.
5. Prepare a ready-to-submit marketing review summary for each unapproved change.

Output format:
- Weekly drift summary: URLs checked, clean URLs, approved changes, unapproved changes by risk level
- Detailed diff table: URL | Change Type | Risk Level | Before Text | After Text | Approval Match | Rule Citation
- Draft marketing review submission packets for unapproved changes

Rules:
- Quote exact before-and-after text and cite the URL and capture timestamp for every change.
- Separate factual text differences from compliance risk judgment.
- Do not modify website content or issue final approvals; route all unapproved drift to a human reviewer.
```

## FAQ

### How does this support SEC Rule 204-2 books and records?

Maintaining dated snapshots and change logs for public advertisements helps demonstrate that the firm preserved versions of its public communications and supervised updates.

### What website edits trigger Marketing Rule scrutiny most often?

Adding client logos or quotes without testimonial disclosures, updating AUM or strategy performance numbers without net/gross parity, and editing footer disclaimers.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
