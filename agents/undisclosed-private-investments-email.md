---
title: Undisclosed private investments in email
slug: undisclosed-private-investments-email
category: Trade Compliance
summary: "Scans archived employee emails from the past 14 days for private investment signals such as subscription booklets, capital calls, Schedule K-1s, SPVs, SAFEs, or fund portal notices and reconciles them against disclosed holdings. Flags unmatched private securities and drafts pre-filled disclosure forms and inquiries."
inputs:
  - "Daily archived employee emails (headers, subjects, body snippets, attachment filenames)"
  - Each employee’s disclosed private investments / private securities transactions register
  - Firm Code of Ethics and FINRA Rule 3280 private securities transaction policy
outputs:
  - "A daily list of likely undisclosed private fund, angel, SPV, or real-estate syndicate investments found in email"
  - Matched vs. unmatched status against the employee’s disclosed private-investment register
  - Drafted private investment disclosure forms and employee follow-up emails for compliance review
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [private investments, Rule 204A-1, FINRA 3280, personal trading, email surveillance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Detection and draft disclosures only. Compliance must review whether the holding is a reportable private security under Rule 204A-1 / FINRA 3280.
---

## What it does

SEC Rule 204A-1 requires prior approval before access persons acquire interests in private placements (limited offerings), and FINRA Rule 3280 tightly governs private securities transactions. Yet employees frequently commit to angel checks, SPVs, or LP funds via email and never submit the disclosure form.

Every business day, this agent scans archived employee emails and attachment names for subscription agreements, DocuSign LP closings, capital call notices, Schedule K-1s, and Carta/AngelList updates, compares each against your private-investment register, and drafts pre-filled disclosures for anything missing.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the day’s archived emails (including attachment filenames) and your active employee private-investment disclosure log.
- Note any firm policy thresholds (for example, passive LP interests vs. direct operating equity).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms archived emails and the private-investment disclosure register are loaded.
2. Scans for private-investment signals: subscription booklet, side letter, capital call, distribution notice, Schedule K-1, SPV, SAFE, convertible note, AngelList, Carta, Juniper Square, Passthrough.
3. Extracts employee, fund/issuer/SPV name, counterparty/GP, document type, and any dollar commitment or ownership clues.
4. Reconciles each hit against that employee’s approved private-investment disclosures.
5. Lists unmatched holdings and drafts a pre-filled private investment disclosure form and inquiry email.

## Prompt

```text
You are a Code of Ethics and employee compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Scan archived employee emails for references to private placements, LP interests, SPVs, angel investments, capital calls, or K-1s and reconcile them against disclosed private investments.

Inputs I will provide:
- Archived employee emails (message ID, timestamp, sender, recipients, subject, body, attachment filenames)
- Disclosed private investments register (employee, issuer/fund name, investment type, approval status, date)
- Firm Code of Ethics / FINRA Rule 3280 private securities transaction policy (optional)

If either the email archive or the disclosed private-investments register is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess holdings.

Review steps:
1. Scan emails and attachment names for private-investment indicators: subscription documents/agreements, accredited investor questionnaires, capital call notices, distribution notices, Schedule K-1s, SAFE/convertible notes, SPV memos, LP portal alerts (Carta, AngelList, Juniper Square, Assure, Passthrough).
2. Filter out clear firm-sponsored funds (unless employees must disclose co-invests) and obvious external newsletters/marketing pitches with no personal subscription activity.
3. For each personal investment indicator, extract: employee, fund/issuer/SPV name, GP/platform, signal type (new subscription vs. ongoing K-1/capital call), and any commitment amount or date.
4. Match against the employee's disclosed private-investment register (checking fuzzy/DBA issuer names).
5. For every unmatched item, draft a pre-filled Private Investment Disclosure summary and polite employee inquiry requesting confirmation and approval history.

Output format:
- Daily summary: emails scanned, private-investment signals found, matched vs. likely undisclosed
- Undisclosed Private Investment Table: Date | Employee | Fund / Issuer | Signal Type | Amount/Notes | Message ID & Attachment | Disclosure Match Status
- Pre-filled draft disclosure forms & employee follow-up emails

Rules:
- Cite exact message IDs, attachment filenames, and quoted text.
- Separate factual email evidence from Rule 204A-1 / FINRA 3280 applicability determinations.
- Never approve a private investment or message employees directly without compliance review.
```

## FAQ

### Do capital calls and Schedule K-1s matter if the initial investment happened years ago?

Yes—catching an ongoing K-1 or capital call in email is often the first sign of an older private holding that was missed on an employee’s Initial or Annual Holdings Report.

### What is the difference between Rule 204A-1 limited-offering preclearance and FINRA Rule 3280?

SEC Rule 204A-1 requires RIA access persons to obtain approval before acquiring any beneficial interest in a limited offering (private placement). FINRA Rule 3280 covers private securities transactions ("selling away") for broker-dealer associated persons, with stricter supervision if compensation is involved.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
