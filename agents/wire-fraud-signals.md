---
title: Wire fraud signals
slug: wire-fraud-signals
category: Trade Compliance
summary: "Screens archived inbound emails and texts from the past 7 days for wire, ACH, or banking-instruction changes alongside spoofing indicators such as display-name mismatches, look-alike domains, free-webmail switches, and urgency or secrecy cues. Flags Critical and High signals with a mandatory callback checklist."
inputs:
  - "Daily inbound emails and text messages mentioning wires, ACH, distributions, banking details, or urgent transfers"
  - Known client email domains and firm wire-verification policy (mandatory callback rules)
  - "Recent outbound wire requests or CRM contact list (optional, for sender cross-check)"
outputs:
  - "Same-day fraud-signal alerts ranked by risk (domain spoofing, last-minute instruction change, urgency/secrecy cues)"
  - Side-by-side comparison of sender address/domain vs. client record on file
  - Pre-filled callback verification checklist for operations and compliance before any funds move
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [wire fraud, cybersecurity, communications surveillance, operations, FINRA, SEC]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Fraud alerting only. Operations must independently verify every money-movement request by calling the client at a pre-established phone number on file.
---

## What it does

Business email compromise (BEC) and vendor/client impersonation remain the leading source of operational fraud losses at advisory firms. Attackers routinely hijack or spoof a client’s email address and ask for an urgent wire change while traveling.

This agent scans daily inbound emails and texts for money-movement cues, inspects sender domains and reply-to headers for look-alike spoofing, spots urgency or "do not call" social-engineering language, and sends a same-day verification brief to compliance and operations.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide inbound communications involving money movement along with email headers (From, Reply-To) and your known client email/domain list.
- Specify your firm’s mandatory callback verification threshold and procedure.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies inbound message headers/bodies and wire verification policy are loaded.
2. Screens for money-movement signals (wire, ACH, Fedwire, routing/account changes, urgent closing, new beneficiary, travel excuse, "call isn’t working").
3. Inspects From vs. Reply-To addresses for subtle typosquatting, homoglyphs, or sudden switch from a corporate domain to a free webmail address.
4. Flags high-risk indicators (changed bank instructions, third-party payee, urgency, secrecy) and prepares a mandatory callback checklist.
5. Formats same-day alerts for operations and compliance.

## Prompt

```text
You are a fraud and compliance surveillance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Screen inbound emails and texts for potential wire fraud, business email compromise (BEC), or unauthorized money-movement instruction changes.

Inputs I will provide:
- Daily inbound emails and texts (message ID, timestamp, From address, Reply-To address, display name, subject, body)
- Known client/vendor email addresses on file (optional)
- Firm money-movement verification policy (callback requirements, dual approval)

If the inbound messages are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess sender headers.

Review steps:
1. Identify all messages referencing wires, ACH transfers, distributions, capital calls, invoice payments, or changes to bank routing/account numbers.
2. Inspect sender metadata for spoofing red flags: mismatch between display name and email domain, From vs. Reply-To mismatch, look-alike/typosquatted domains, or sudden shift to a free webmail account.
3. Scan body text for social-engineering indicators: unusual urgency ("need this before 2pm cutoff"), travel/unavailable-by-phone excuses ("in meetings all day, email only"), requests to bypass normal verification, or new third-party beneficiaries.
4. Cross-check against known addresses on file if provided, and score each signal (Critical, High, Medium).
5. Generate an immediate verification checklist reminding operations to call back on a trusted phone number already on file—never a number inside the suspect email.

Output format:
- Same-day fraud alert summary: messages scanned, Critical/High alerts
- Alert table: Timestamp | Message ID | Sender / Reply-To | Client/Vendor Referenced | Risk Level | Red Flags Detected | Mandatory Verification Step
- Detailed verification brief for each Critical/High alert

Rules:
- Cite exact headers, message IDs, and quoted phrases for every alert.
- Separate factual header/text anomalies from fraud risk judgment.
- Never approve or execute a wire transfer; direct every suspect request to operations and compliance for independent out-of-band phone verification.
```

## FAQ

### What is the most reliable control against wire fraud?

Independent out-of-band voice verification using a phone number already stored in your CRM or custodial profile—never a phone number provided in the email or text requesting the wire.

### Why check Reply-To separately from the From address?

Attackers often spoof a familiar display name or send from a compromised relay while setting a Reply-To address on an attacker-controlled look-alike domain.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
