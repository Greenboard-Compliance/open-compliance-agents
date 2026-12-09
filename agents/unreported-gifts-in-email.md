---
title: Unreported gifts in email
slug: unreported-gifts-in-email
category: "Gifts & Hospitality"
summary: "Scans archived employee emails from the past 14 days for gift deliveries, event tickets, hosted dinners, outings, and wholesaler hospitality, and matches extracted details against submitted G&E disclosures within a 14-day window. Flags unmatched items and drafts reminders requesting disclosure or confirmation of decline."
inputs:
  - Daily archived employee emails (inbound and outbound)
  - "Submitted Gifts & Entertainment (G&E) disclosures and preclearances for the period"
  - "Your firm’s G&E policy (dollar limits, FINRA Rule 3220 $100 gift cap, entertainment vs. gift definitions, reporting window)"
outputs:
  - "A daily list of likely unreported gifts, meals, event tickets, or hospitality found in email"
  - "Cross-reference status showing matched vs. unmatched G&E form submissions"
  - "Drafted polite reminder emails to each employee requesting confirmation or a G&E disclosure"
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [gifts and entertainment, FINRA 3220, SEC, conflicts of interest, email surveillance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Detection and draft reminders only. A compliance reviewer must confirm whether an item was business hospitality, a declined gift, or an unreported G&E violation."
---

## What it does

Employees frequently accept sporting tickets, conference dinners, holiday gift baskets, or golf outings over email and forget to log them in the Gifts & Entertainment system—creating exposure under FINRA Rule 3220 ($100 annual gift cap) and Investment Advisers Act fiduciary rules.

Every business day, this agent scans archived employee emails for gift and hospitality cues, matches them against submitted G&E forms by employee, counterparty, and approximate date, and drafts clear follow-up reminders for anything missing.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the day’s archived emails alongside recent G&E submissions and your firm’s G&E policy thresholds.
- Clarify whether internal firm meals or declined invitations should be excluded.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms archived emails, submitted G&E records, and policy rules are loaded.
2. Scans emails for gift deliveries (tracking/basket/wine/swag), ticket transfers (Ticketmaster, concerts, suites), hosted dinners, golf/outings, and wholesaler hospitality.
3. Extracts the employee, counterparty/firm, event or item description, date, and any mentioned dollar value.
4. Matches each extracted item against submitted G&E disclosures within a +/- 14-day window.
5. Lists unmatched items and drafts a friendly compliance reminder asking the employee to submit a G&E form or confirm the gift was declined/paid personally.

## Prompt

```text
You are an employee compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Scan archived employee emails for gifts, event tickets, meals, or hospitality and reconcile them against submitted Gifts & Entertainment (G&E) disclosures.

Inputs I will provide:
- Archived employee emails (message ID, timestamp, sender, recipients, subject, body)
- Submitted G&E disclosures / preclearances (employee, counterparty, type, value, date)
- Firm G&E policy (reporting thresholds, FINRA Rule 3220 $100 gift limit, entertainment attendance rules)

If either the archived emails or the G&E submission log is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess.

Review steps:
1. Scan emails for G&E indicators: gift deliveries ("sent a gift basket", "shipping address for a thank-you gift", FedEx/wine/gift cards), event tickets (Ticketmaster, suite passes, concerts, sports), hosted meals/dinners/drinks ("dinner is on us", "table at..."), and golf/travel hospitality—especially involving product wholesalers, brokers, custodians, or clients.
2. Exclude clear internal-only team events, declined invitations (note as "Declined" if confirmed in thread), and items clearly below de minimis policy exclusions (e.g., promotional logo items under threshold).
3. Match each remaining item against the G&E submission log by employee, counterparty/company, and date (+/- 14 days).
4. Flag unmatched items and note whether a gift (host not attending) vs. business entertainment (host attending) may implicate the FINRA Rule 3220 $100 limit or RIA conflict rules.
5. Draft a concise, non-accusatory reminder email for each unmatched item asking the employee to log the disclosure, confirm fair market value, or verify it was declined/split.

Output format:
- Daily reconciliation summary: emails scanned, G&E items detected, matched to forms, unmatched exceptions
- Unmatched G&E table: Date | Employee | Counterparty | Type (Gift vs. Entertainment) | Est. Value | Message ID & Excerpt | Policy Consideration
- Draft employee follow-up emails (ready for compliance review)

Rules:
- Cite exact message IDs, dates, and quoted text behind every finding.
- Separate email facts from assumptions about whether the employee attended or accepted.
- Never send messages to employees or penalize records automatically; route all drafts for compliance review.
```

## FAQ

### What is the difference between a gift and business entertainment under FINRA Rule 3220?

If the giver attends the meal or event with the recipient, FINRA generally treats it as business entertainment (subject to firm reasonableness and reporting rules). If the giver is absent—such as sending tickets or a gift basket—it is a gift subject to the $100 per-person annual limit.

### Why check +/- 14 days when matching emails to G&E forms?

Employees often receive an email invitation weeks before an event or log a gift several days after delivery; a date window prevents false-positive mismatches.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
