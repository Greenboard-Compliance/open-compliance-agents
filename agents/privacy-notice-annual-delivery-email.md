---
title: Privacy notice annual delivery check
slug: privacy-notice-annual-delivery-email
category: Regulatory Filings
summary: "Checks the firm’s privacy policy for FAST Act annual-notice exception eligibility and reviews archived outbound emails and compliance library delivery records from the past 12 months for Regulation S-P privacy notice distribution. Flags bounced, missing, or unconsented e-deliveries and drafts catch-up notices."
inputs:
  - "Active individual/retail client roster covered by Regulation S-P (client name, email, start date, delivery preference)"
  - "Archived outbound emails from the calendar year showing privacy notice deliveries (attachments, links, subject lines, bounces)"
  - "Exemption determination (e.g., whether the firm qualifies for the FAST Act annual privacy notice exception under Reg S-P)"
outputs:
  - A client-by-client Regulation S-P privacy notice delivery audit table
  - List of covered customers with no verified delivery or bounced delivery
  - Drafted annual privacy notice delivery emails for any missing customers
cadence: Annually
integrations: [Upload files, Any MCP connector]
tags: [privacy notice, Reg S-P, annual delivery, books and records, SEC, FINRA]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Audit and draft outreach only. Compliance must confirm whether the firm qualifies for the FAST Act annual-notice exemption or requires full delivery.
---

## What it does

Under SEC Regulation S-P, firms that share nonpublic personal information outside statutory exceptions—or that changed their privacy policies since the last notice—must deliver an annual privacy notice to customers.

Running ahead of year-end (for example, December 1), this agent checks whether the firm qualifies for the annual-notice exemption, reconciles archived outbound emails and mail logs against your customer list where delivery is required, flags bounced or missed customers, and drafts catch-up delivery emails.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Confirm whether your firm shares customer data in a way that requires annual privacy notice delivery (or if you send an annual notice voluntarily as firm policy).
- Export your active individual customer roster and archived outbound emails (plus any postal/portal batch logs).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the covered customer roster, outbound email archive, and firm privacy-notice policy are loaded.
2. First checks FAST Act annual-notice exception criteria (does the firm share only within exceptions and has the policy remained unchanged?) if provided.
3. Matches covered individual customers against archived privacy-notice emails (checking subject, attachment/link, and bounce-back alerts) and supplemental mail/portal logs.
4. Flags missed, bounced, or unconsented e-deliveries.
5. Outputs a clean audit log and drafted delivery email for missing customers.

## Prompt

```text
You are a privacy and regulatory compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Verify annual Regulation S-P privacy notice delivery across covered customers using archived outbound emails (and any postal/portal logs), and draft catch-up notices where delivery is missing.

Inputs I will provide:
- Covered individual/natural-person customer roster (customer name, email, onboarding date, e-delivery consent status)
- Archived outbound emails for the year (message ID, timestamp, recipients, subject, attachments, bounce/NDR indicators)
- Supplemental postal or portal delivery log (optional)
- Firm privacy notice policy (whether annual delivery is required under Reg S-P or voluntary policy, and whether privacy policy changed this year)

If the customer roster or outbound email archive is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not assume delivery occurred without evidence.

Review steps:
1. Confirm Reg S-P scope: exclude purely institutional entity accounts if excluded by policy, and note whether the firm relies on the FAST Act annual-delivery exception or delivers annually to all natural-person customers.
2. Search archived outbound emails to each covered customer for privacy notice deliveries (by subject, body, or attachment), verifying no bounce/NDR failure occurred.
3. Cross-check unmatched customers against any postal/portal delivery log.
4. List every covered customer with No Delivery Found, Bounced Email, or Missing E-Delivery Consent.
5. Draft a clear annual privacy notice delivery email (referencing attachment/link to the firm's current Privacy Notice) for missing customers.

Output format:
- Annual Privacy Notice Audit Summary (covered customers, verified deliveries, missing/bounced count, FAST Act exception status)
- Missing & Exception Customer Table: Customer | Email | Consent Status | Issue | Recommended Action
- Draft catch-up delivery email template
- Verified Delivery Evidence Log (Customer | Date | Message ID / Channel)

Rules:
- Cite exact message IDs, timestamps, or mail log entries for every verified delivery.
- Never send customer emails automatically; present drafts for compliance approval.
```

## FAQ

### When is a firm exempt from sending an annual Regulation S-P privacy notice?

Under the FAST Act statutory exception, a firm generally need not send an annual notice if it only shares nonpublic personal information under permitted exceptions (no opt-out required) AND has not changed its privacy policies or practices since the last notice sent.

### Does Regulation S-P apply to corporate or institutional clients?

Regulation S-P protects "consumers" and "customers" who are individuals obtaining financial products or services primarily for personal, family, or household purposes—not institutional entities.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
