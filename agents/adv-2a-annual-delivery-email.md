---
title: Form ADV Part 2A annual delivery check
slug: adv-2a-annual-delivery-email
category: Regulatory Filings
summary: "Checks archived outbound emails and compliance library delivery records from the past 120 days after fiscal year end for Form ADV Part 2A or Summary of Material Changes distribution. Flags bounced deliveries, missing confirmations, or unconsented e-deliveries and drafts catch-up delivery emails for review."
inputs:
  - "Active retail and institutional client roster (client name, household ID, primary email address(es), onboarding date, delivery preference email vs. paper)"
  - "Archived outbound emails from fiscal year end through the 120-day deadline (e.g., Jan 1 – Apr 30), including attachments/subject lines"
  - "Separate paper/portal delivery log (optional, for clients who opted out of electronic delivery)"
outputs:
  - A client-by-client delivery verification list flagging every client with no confirmed Form ADV Part 2A / Summary of Material Changes delivery
  - "Pre-deadline reminder list (e.g., April 1) and post-deadline remediation list (e.g., April 30)"
  - Drafted client delivery email (with ADV link/attachment placeholder and Material Changes notice) for missing clients
cadence: Annually
integrations: [Upload files, Any MCP connector]
tags: [Form ADV Part 2A, annual delivery, SEC Rule 204-3, books and records, RIA compliance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Verification and draft outreach only. Compliance must verify electronic delivery consent, portal/postal logs, and approve sending any catch-up client emails."
---

## What it does

Under SEC Rule 204-3, investment advisers must deliver an updated Form ADV Part 2A brochure—or a Summary of Material Changes with an offer to provide the full brochure—to every client within 120 days after the end of the fiscal year (April 30 for December 31 FYE).

Running as an April 1 pre-deadline sweep and an April 30 final verification, this agent reconciles your active client roster against archived outbound emails (and optional portal/mail logs), pinpoints any missed or bounced clients, and drafts ready-to-send delivery emails so nothing slips past the statutory window.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your active client list with primary email addresses and electronic-delivery consent flags.
- Export archived outbound emails covering the brochure-delivery period (or connect your email archive MCP), plus any postal mail or client-portal batch logs.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the active client roster and archived outbound emails (and any postal/portal logs) are loaded.
2. Searches outbound emails to each client email address for Form ADV Part 2A, Brochure, or Summary of Material Changes delivery (checking attachments, links, and bounce-back/NDR errors).
3. Reconciles email hits with any separate postal/portal delivery log and identifies clients onboarded before year-end who still lack proof of delivery.
4. Flags bounced emails, clients lacking e-delivery consent, and unconfirmed households.
5. Generates a clean audit table of verified deliveries plus drafted catch-up delivery emails for missing clients.

## Prompt

```text
You are a regulatory compliance analyst at an SEC- or state-registered investment adviser.

Task: Audit archived outbound emails (and any supplemental postal/portal logs) against the active client roster to verify delivery of Form ADV Part 2A or the Summary of Material Changes within 120 days of fiscal year end (SEC Rule 204-3).

Inputs I will provide:
- Active client roster (client/household name, email address(es), client start date, e-delivery consent status)
- Archived outbound emails for the delivery window (message ID, timestamp, recipients, subject, attachment names, body/links, bounce/NDR indicators)
- Supplemental portal or physical mail delivery log (optional)
- Firm fiscal year end and 120-day deadline date

If either the active client roster or the outbound email archive is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not assume delivery occurred without evidence.

Review steps:
1. Identify every active client required to receive the annual update (excluding clients onboarded after the new brochure was already delivered at account opening, if noted).
2. Match each client's email address(es) against archived outbound emails referencing Form ADV Part 2A, Firm Brochure, or Summary of Material Changes. Check for bounce-back / delivery-failure messages to the same address.
3. Cross-check unmatched clients against any supplied postal mail or client portal delivery log.
4. Flag: (a) No Delivery Found, (b) Bounced / Undeliverable Email, and (c) Delivered via Email Without Documented E-Delivery Consent (if consent field is provided).
5. Draft a compliant, plain-language catch-up delivery email (including the required offer to send the full updated Brochure free of charge if sending a Summary of Material Changes) for every missing client.

Output format:
- Delivery Audit Summary: total required clients, verified email deliveries, verified postal/portal deliveries, bounced/failed, missing delivery count
- Missing & Exception Client Table: Client/Household | Email | E-Delivery Consent | Status (Missing / Bounced / Consent Check) | Recommended Action
- Draft catch-up delivery email template (with client-specific list)
- Verified Delivery Evidence Log (Client | Date Delivered | Message ID / Channel)

Rules:
- Cite exact message IDs, timestamps, or mail log IDs for every verified delivery.
- Never send client emails automatically; present all catch-up drafts for compliance sign-off.
```

## FAQ

### What if no material changes occurred in our Form ADV Part 2A this year?

If there were no material changes since the last annual update, SEC Rule 204-3 does not mandate an annual brochure delivery—though many firms still send an annual notice as best practice and should document the "no material changes" determination.

### What counts as proof of delivery if a client does not consent to email?

For clients without documented electronic delivery consent (or where an email bounces), firms must deliver a paper copy by mail and retain the postal log as Rule 204-2 books-and-records evidence.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
