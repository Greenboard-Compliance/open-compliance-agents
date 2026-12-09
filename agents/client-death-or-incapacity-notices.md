---
title: Client death or incapacity notices
slug: client-death-or-incapacity-notices
category: Client Due Diligence
summary: "Scans archived inbound emails and texts from the past 7 days for death, probate, executor, hospice, diminished capacity, or Power of Attorney notices while filtering out unrelated condolences. Flags potential client death or FINRA Rule 2165 incapacity events and prepares an operations checklist and draft acknowledgment."
inputs:
  - "Daily archived inbound emails, texts, and voicemail/meeting transcripts"
  - "Firm account-handling SOP for deceased or incapacitated clients (FINRA Rule 2165 trusted contact / senior protection, trading freeze, estate/executor documentation, fee-billing pause)"
outputs:
  - "Same-day high-priority alerts identifying the affected client, reporting party, relationship (spouse, child, executor, attorney), and exact message citation"
  - "Tailored operational & compliance follow-up checklist (verify authority, halt discretionary/automated trades as required, pause/prorate advisory fees, log trusted-contact outreach)"
  - Drafted empathetic acknowledgment email template for advisor and compliance review
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [client death, incapacity, FINRA 2165, trusted contact, senior investors, operations]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Alerting and checklist prep only. Operations, legal/estate specialists, and the advisor must verify legal authority (death certificate, letters testamentary, POA) before freezing, distributing, or disclosing account information."
---

## What it does

When a spouse, adult child, or estate attorney emails an advisor saying a client passed away or suffered cognitive incapacity, continuing to auto-rebalance, charge advisory fees, or share account details with an unauthorized caller creates severe legal and fiduciary risk.

Every business day, this agent scans inbound communications for death, bereavement, executor, probate, power-of-attorney, or incapacity notices, flags the client and reporting party immediately, and prepares a structured operations and compliance checklist—protecting client privacy and estate rules from hour one.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide daily inbound communications and your firm’s bereavement / incapacity / FINRA Rule 2165 SOP.
- Clarify escalation recipients (assigned advisor, operations estate desk, and compliance).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms inbound communications and firm estate/incapacity SOP are loaded.
2. Scans messages for bereavement, death, passing away, funeral, obituary, executor, probate, letters testamentary, hospice, dementia, stroke, guardianship, or invoking a Power of Attorney.
3. Filters out general condolence notes about third parties (e.g., an employee’s relative or public figure) vs. notices concerning a client or account holder.
4. Distinguishes Death Notice vs. Incapacity / Diminished Capacity Notice (which triggers FINRA Rule 2165 / senior vulnerability protections).
5. Outputs an urgent alert brief, an account-handling checklist (billing, trading, privacy, POA/estate verification), and an empathetic draft acknowledgment.

## Prompt

```text
You are a client-protection and compliance surveillance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Screen daily inbound communications for notices of a client's death or diminished capacity/incapacity, and prepare immediate escalation alerts and account-handling steps for the advisor, operations, and compliance.

Inputs I will provide:
- Daily inbound emails, texts, or transcripts (message ID, timestamp, sender, recipients, subject, body)
- Firm estate, incapacity, and FINRA Rule 2165 / senior investor SOP (optional)

If inbound communications are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not fabricate client notices.

Review steps:
1. Scan inbound messages for indicators of client death (passed away, deceased, funeral, estate, executor, personal representative, probate, death certificate, letters testamentary) or client incapacity (hospitalized/unresponsive, dementia, Alzheimer's, cognitive decline, invoking durable POA, guardianship, conservatorship).
2. Exclude non-client references (e.g., passing of an employee's family member or public news) and flag uncertain cases for verification.
3. Extract: affected client name(s), notice category (Death vs. Incapacity/Vulnerability), reporting person's name/contact/claimed relationship, date reported, and any attached documents mentioned.
4. Generate the exact immediate operational & compliance checklist:
   - For Death Notices: place privacy/authority hold (do not disclose account balances until legal authority verified), notify custodian estate desk, review/pause automated trading or model rebalancing per advisory agreement, check advisory fee billing/proration, request certified death certificate & letters testamentary/trustee acceptance.
   - For Incapacity / Diminished Capacity Notices: verify whether a valid Durable POA or Trusted Contact (FINRA Rule 4512) is on file, assess FINRA Rule 2165 / state senior-exploitation hold considerations if suspicious disbursements are requested, and escalate to CCO/Operations before acting on third-party instructions.
5. Draft a warm, careful, non-committal draft acknowledgment note for the advisor (reminding the advisor not to share confidential account details until authority is confirmed).

Output format:
- URGENT Daily Alert Summary
- Detected Notice Table: Date | Client | Type (Death vs. Incapacity) | Reporting Party & Claimed Role | Message ID | Immediate Priority
- Account-Handling & Compliance Checklist per case
- Draft Advisor Acknowledgment Template (respecting privacy/authority guardrails)

Rules:
- Cite exact message IDs, timestamps, and quoted excerpts.
- Never freeze accounts, pause billing, or send external messages automatically; escalate immediately to the advisor, operations, and compliance.
```

## FAQ

### Why must advisors avoid sharing account balances immediately when a family member reports a death?

Until the firm verifies the caller’s legal authority (executor, court-appointed personal representative, or successor trustee under a trust), disclosing nonpublic account information can violate Regulation S-P and estate law.

### How does FINRA Rule 2165 interact with client incapacity notices?

If a firm reasonably believes financial exploitation of a senior or vulnerable adult may be occurring, Rule 2165 permits temporary holds on disbursements (and securities transactions under amended rules) while contacting the trusted contact person and investigating.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
