---
title: Political contribution receipts in email
slug: political-contribution-receipts-email
category: Conflicts of Interest
summary: "Scans archived employee emails from the past 14 days for campaign and PAC donation receipts (such as ActBlue, WinRed, or Anedot) while filtering out fundraising solicitations, and reconciles amounts and dates against political contribution preclearances and disclosures. Flags unmatched or recurring donations."
inputs:
  - "Daily archived employee emails (headers, subjects, bodies)"
  - "Submitted political contribution preclearances and disclosures (employee, recipient/committee, amount, date, status)"
  - "Firm Pay-to-Play / Political Contributions policy (SEC Rule 206(4)-5 covered associate rules, $150/$350 de minimis limits, preclearance requirements)"
outputs:
  - A daily list of political contribution receipts found in email lacking a matching preclearance or disclosure
  - "Extracted contribution details (employee, recipient/platform, amount, date, federal/state/local office clue)"
  - Drafted employee follow-up inquiry and pre-filled disclosure record for pay-to-play review
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [political contributions, pay-to-play, Rule 206(4)-5, ActBlue, WinRed, email surveillance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Detection and reconciliation only. Compliance and legal counsel must assess whether any unprecleared contribution triggers SEC Rule 206(4)-5 or MSRB Rule G-37 fee/business bans.
---

## What it does

A single unprecleared $500 political donation to a state treasurer or city official by a covered associate can trigger a two-year ban on receiving advisory fees from that government entity’s pension plan—yet employees routinely donate via ActBlue, WinRed, or Eventbrite on their phones and receive receipts in work email.

Every business day, this agent scans archived employee emails for political donation receipts, extracts the recipient committee, amount, and date, reconciles each against your preclearance log, and flags unprecleared donations immediately for pay-to-play review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export daily archived emails alongside your political contribution preclearance/disclosure register.
- Confirm firm rules—such as whether all employees or only covered associates must preclear contributions, and whether spouse/household receipts also trigger review.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms archived emails and political contribution preclearances are loaded.
2. Scans for donation receipt signals (ActBlue, WinRed, Anedot, NGP VAN, "Friends of...", "for Governor/Mayor/Treasurer/Congress", FEC/PAC contribution receipts, recurring monthly donation receipts).
3. Filters out pure political fundraising solicitations/newsletters where no actual donation receipt or payment confirmation appears.
4. Extracts employee, recipient candidate/committee/PAC, office level if stated (federal vs. state/local), dollar amount, and transaction date, then matches against preclearances.
5. Flags unmatched contributions (noting recurring monthly receipts separately) and drafts an immediate compliance inquiry.

## Prompt

```text
You are a pay-to-play compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Scan archived employee emails for political contribution receipts (campaign committees, PACs, ActBlue, WinRed, Anedot) and reconcile them against submitted political contribution preclearances.

Inputs I will provide:
- Archived employee emails (message ID, timestamp, sender, recipients, subject, body)
- Political contribution preclearance / disclosure log (employee, candidate/committee, office, amount, date, approval status)
- Firm political contribution policy (preclearance requirement, covered-associate scope, de minimis thresholds)

If either the archived emails or the political contribution log is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess amounts or candidates.

Review steps:
1. Distinguish actual contribution confirmations/receipts (e.g., "Thank you for your contribution of $...", ActBlue/WinRed/Anedot receipt, recurring donation charge, campaign fundraiser ticket confirmation) from generic fundraising spam/appeals with no payment.
2. Extract from each receipt: employee, candidate/committee/PAC name, platform, office sought (federal vs. state/local/municipal if shown), dollar amount, contribution date, and whether it is a recurring monthly charge.
3. Match each extracted receipt against the employee's preclearance log by candidate/committee, approximate date (+/- 14 days), and dollar amount.
4. Flag unmatched receipts immediately, prioritizing state/local officials, state/municipal treasurers, and contributions >$150 / >$350 (or any unprecleared amount if firm policy requires 100% preclearance).
5. Draft a prompt compliance follow-up message asking the employee to confirm the recipient's office, whether they are eligible to vote for the candidate, and submit a retroactive disclosure for legal review.

Output format:
- Daily Pay-to-Play Receipt Summary: emails scanned, receipts confirmed, matched to preclearance, unprecleared exceptions
- Unmatched Contribution Receipts Table: Date | Employee | Recipient / PAC | Office Level | Amount | Platform | Recurring? | Message ID | Priority
- Draft Employee Follow-Up & Legal Review Intake Note

Rules:
- Cite exact message IDs, receipt timestamps, and dollar amounts.
- Never determine on your own whether a two-year fee timeout under Rule 206(4)-5 or MSRB G-37 applies—flag immediately for CCO and Legal Counsel.
```

## FAQ

### Why do recurring $25 monthly ActBlue or WinRed donations matter?

Small recurring monthly donations can quietly cross the $150 or $350 aggregate per-election limit over an election cycle, and each installment counts as a contribution if unprecleared.

### Do federal-only congressional donations trigger SEC Rule 206(4)-5?

Rule 206(4)-5 focuses on state and local government officials (and federal candidates who currently hold a covered state or local office, such as a sitting governor running for U.S. Senate)—which is why checking the candidate’s current office matters.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
