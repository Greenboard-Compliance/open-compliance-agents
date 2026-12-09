---
title: Reg S-P text incident response
slug: reg-s-p-text-incident-autopilot
category: Recordkeeping
summary: "Inspects detected client PII exposures in text or unencrypted messaging against the firm’s Regulation S-P incident response plan, assessing exposed data types, recipients, and external access risk. Maps containment steps and the 30-day customer-notice clock, and drafts an internal escalation memo and conditional notice."
inputs:
  - The flagged message alert or incident summary (avoiding unnecessary raw SSNs; use masked/tokenized identifiers where possible)
  - Your firm’s Regulation S-P Incident Response Plan (IRP) and notification timeline thresholds
  - "Vendor/channel encryption and recipient details (internal vs. external, authorized vs. misdirected)"
outputs:
  - "A structured Reg S-P incident assessment record with key timeline milestones (detection date, 30-day customer notice clock assessment)"
  - "Internal escalation brief for the CCO, CISO, and legal counsel"
  - Drafted remediation steps and conditional customer notification template for legal/compliance review
cadence: On event
integrations: [Upload files, Any MCP connector]
tags: [Reg S-P, incident response, PII, cybersecurity, text messaging, SEC]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Draft incident workflow only. Legal counsel and the CCO must make all breach-determination and notification decisions under Regulation S-P; never paste unredacted SSNs into unauthorized tools.
---

## What it does

Under the SEC’s amended Regulation S-P, advisers and broker-dealers must maintain written incident response programs and notify affected individuals as soon as practicable—and generally within 30 days—after becoming aware of unauthorized access to or use of sensitive customer information.

When your archive or DLP detects client SSNs, account numbers, or credentials transmitted over SMS or an insecure channel, this agent structures the incident intake record, evaluates exposure scope (misdirected recipient vs. unencrypted transit vs. authorized internal error), tracks statutory clocks, and drafts internal escalation memos and legal-review notice templates.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Mask raw SSNs, full account numbers, and passwords before pasting any text excerpt into an external AI assistant.
- Provide your firm’s Reg S-P Incident Response Plan and key escalation contacts (CCO, CISO, outside counsel).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the incident/alert details (with raw secrets masked) and the firm’s Reg S-P IRP are loaded.
2. Assesses the PII types exposed, transmission channel, intended vs. actual recipients, and whether unauthorized external access occurred.
3. Maps key regulatory timestamps: detection timestamp, containment actions needed, 30-day Reg S-P customer-notice assessment deadline, and state breach-law check prompts.
4. Drafts an internal escalation memo for CCO/CISO/legal and containment instructions (e.g., recall/delete confirmation, account monitoring/password reset).
5. Prepares a conditional draft customer notice containing all amended Reg S-P required elements, clearly marked for legal determination.

## Prompt

```text
You are a privacy and compliance incident analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer under amended SEC Regulation S-P.

Task: Triage a detected exposure of sensitive customer information (such as SSNs, account numbers, or credentials) in SMS/text or messaging, structure the incident record, track notification timelines, and draft internal escalation and conditional notice documents.

Inputs I will provide:
- Masked alert details (detection timestamp, channel, sender, recipient type/domain, PII categories detected, whether misdirected or unencrypted)
- Firm Regulation S-P Incident Response Plan (IRP) and escalation contacts
- Containment actions already taken (if any)

PRIVACY SAFETY CHECK: If unredacted SSNs, full account numbers, or live passwords appear in the prompt inputs, immediately warn me to redact them and summarize by category/last-4 only before proceeding. If alert details or IRP criteria are missing, stop and ask for them.

Review steps:
1. Document core incident facts: detection timestamp, channel, PII categories involved, number of affected individuals, and whether the data reached an unauthorized external recipient or remained internal/encrypted.
2. Apply amended Reg S-P assessment questions: (a) Was sensitive customer information subject to unauthorized access or use? (b) Is the data reasonably likely to be used in a manner that results in substantial harm or inconvenience? (Flag this explicitly as a legal/CCO determination.)
3. Calculate key response milestones from the detection timestamp: immediate containment (0–24h), forensic/scope verification, legal determination, and the 30-day outer boundary for customer notice if required under Reg S-P (plus prompt to check state AG/consumer laws).
4. Draft immediate containment & remediation checklist (e.g., verify recipient identity, obtain deletion confirmation if misdirected, reset credentials/account flags, preserve archive logs).
5. Draft an internal CCO/CISO/Legal escalation brief and a conditional Reg S-P customer notice template (incident description, data types involved, date/range, firm contact info, protective steps) marked DRAFT FOR LEGAL REVIEW.

Output format:
- Reg S-P Incident Intake Record & Timeline Table
- Assessment Factors & Open Factual Questions
- Immediate Containment Checklist
- Internal Escalation Memo (CCO / CISO / Legal)
- Conditional Draft Customer Notification (marked for legal approval only)

Rules:
- Never echo raw SSNs or passwords in your output.
- Separate verified alert facts from legal determinations; never declare whether a breach is legally reportable on your own.
- Do not send any external or customer messages automatically.
```

## FAQ

### Does every text message containing an account number require a 30-day customer notice under Reg S-P?

No—amended Regulation S-P requires notice when sensitive customer information was, or is reasonably likely to have been, accessed or used without authorization unless the firm determines after reasonable investigation that misuse causing substantial harm or inconvenience is not reasonably likely. Legal and compliance must make that determination.

### Is it safe to paste unredacted client PII into a public AI tool?

No—always mask SSNs, full account numbers, and passwords before using external assistants, and follow your firm’s approved AI and data-classification policies.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
