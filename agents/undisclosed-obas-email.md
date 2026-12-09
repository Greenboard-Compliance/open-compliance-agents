---
title: Undisclosed OBAs in email
slug: undisclosed-obas-email
category: Conflicts of Interest
summary: "Scans archived employee emails from the past 14 days for outside business activity signals—including entity formations, board seats, consulting, speaking royalties, and secondary email signatures—and reconciles them against approved OBA disclosures. Flags unmatched activities and drafts pre-filled OBA forms and inquiries."
inputs:
  - "Weekly archived employee emails (including subjects, bodies, signatures, and attachment names)"
  - Approved Outside Business Activities (OBA) register per employee
  - Firm OBA policy and FINRA Rule 3270 / Form ADV Part 2B Item 4 disclosure rules
outputs:
  - "A weekly list of likely undisclosed outside business activities, board/advisory roles, LLCs, or paid consulting found in email"
  - "Supporting message IDs, quoted excerpts, and entity names extracted per hit"
  - Pre-filled draft OBA disclosure forms and employee follow-up emails for compliance review
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [OBAs, outside business activities, FINRA 3270, Form U4, email surveillance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Detection and draft disclosures only. Compliance must determine whether each activity is a reportable OBA under FINRA Rule 3270 / Form U4 / ADV 2B or an exempt passive/charitable activity.
---

## What it does

Employees routinely join an advisory board, spin up a real estate LLC, do paid expert-network consulting (like GLG or AlphaSights), or sell side services using a personal or work email—forgetting FINRA Rule 3270’s strict prior-written-notice rule.

Every week, this agent scans archived employee emails for OBA signals—second email signatures, LLC/EIN filings, board decks, consulting invoices, speaking honoraria, and side-business domains—reconciles them against your approved OBA register, and drafts pre-filled OBA disclosures for compliance follow-up.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the week’s archived employee emails alongside each employee’s currently approved OBA list.
- Clarify firm exemptions (for example, unpaid non-profit volunteer roles vs. compensated or fiduciary board seats).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms archived emails and the approved OBA register are loaded.
2. Scans for OBA indicators: LLC/Inc formation filings, EIN notices, board/advisory-board invites, consulting/expert-network engagements, speaking/book royalties, real estate management, insurance/tax side practices, or secondary email signatures/titles.
3. Filters out authorized firm affiliates and clearly matched approved OBAs.
4. Assesses conflict potential (compensation, time commitment, investment-related nature, client overlap).
5. Outputs an unmatched OBA queue with pre-filled OBA disclosure drafts and polite employee inquiries.

## Prompt

```text
You are an employee compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Scan archived employee emails for undisclosed Outside Business Activities (OBAs), side ventures, board/advisory seats, LLC formations, or paid consulting, and reconcile them against the approved OBA register.

Inputs I will provide:
- Weekly archived employee emails (message ID, timestamp, sender, recipients, subject, body, email signature, attachment filenames)
- Approved OBA register (employee, outside entity name, role, start date, status)
- Firm OBA policy (FINRA Rule 3270 prior written notice, uncompensated charity rules, Form U4 Item 13 / ADV 2B Item 4 thresholds)

If either the email archive or the approved OBA register is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess approvals.

Review steps:
1. Scan emails and signatures for OBA signals: (a) LLC/Corp formations, registered-agent notices, EIN letters, (b) board of directors, advisory board, trustee, or investment-committee roles, (c) expert-network or paid consulting/speaking/podcasting (honorarium, W-9, 1099, consulting agreement), (d) rental/real-estate syndications or side businesses, and (e) secondary titles or external domains in signatures.
2. Match each candidate entity/activity against the employee's approved OBA register (checking aliases and abbreviations).
3. For unmatched candidates, extract: entity name, employee's apparent role, whether compensation or investment activity appears involved, and potential conflicts with clients or firm duties.
4. Draft a pre-filled OBA Disclosure Form summary and a concise employee follow-up email asking them to confirm the activity and submit formal OBA notice if active.

Output format:
- Weekly OBA Surveillance Summary: emails scanned, OBA signals found, already approved, likely undisclosed
- Undisclosed OBA Table: Date | Employee | Outside Entity | Apparent Role & Compensation Clue | Investment-Related? | Message ID & Excerpt | Priority
- Draft Pre-Filled OBA Forms & Employee Inquiries

Rules:
- Cite exact message IDs, attachment names, and verbatim quotes.
- Separate email evidence from FINRA Rule 3270 / Form ADV Part 2B reportability conclusions.
- Never message employees or record OBA approvals automatically.
```

## FAQ

### Why do expert-network consulting calls (e.g., GLG or Guidepoint) create both OBA and MNPI risks?

Paid consulting calls typically count as reportable outside business activities under FINRA Rule 3270 and carry heightened insider-trading/MNPI risk if the employee discusses public companies or client industries.

### Do uncompensated board seats still need to be disclosed?

Under FINRA Rule 3270, associated persons generally must notify their firm before serving as an officer, director, partner, or fiduciary for any outside business—and even non-profit boards that control investments often require compliance review.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
