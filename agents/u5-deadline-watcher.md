---
title: Form U5 deadline watcher
slug: u5-deadline-watcher
category: Regulatory Filings
summary: "Reviews employee termination records against active broker-dealer and IAR registrations to calculate the 30-calendar-day FINRA Form U5 deadline and intermediate milestones. Screens termination reasons and Item 7 disclosure triggers, and drafts a Form U5 preparation packet and former-rep copy notice."
inputs:
  - "HRIS termination event or offboarding notice (employee name, CRD #, termination effective date, reason voluntary vs. involuntary/permitted to resign, active registrations)"
  - "Any HR/compliance investigation, complaint, or internal review notes surrounding the departure (required for Item 7 disclosure checks)"
  - "Firm registration offboarding SOP (FINRA Article V, Section 3 30-day Form U5 rule and internal copy-to-rep rule)"
outputs:
  - "An exact 30-day Form U5 statutory deadline tracker with automated reminder milestones (Day 7, Day 15, Day 22, Day 28)"
  - "Drafted Form U5 filing checklist covering termination category, Item 7 disclosure verification, and copy-to-former-rep requirement"
  - "Flagged review items if departure involves a customer complaint, internal review, or policy violation"
cadence: On event
integrations: [Upload files, Any MCP connector]
tags: [Form U5, FINRA, termination, registration, offboarding]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Drafting and deadline tracking only. Legal counsel, HR, and the Registration Principal must verify the termination reason and Item 7 disclosures before filing Form U5."
---

## What it does

Under FINRA By-Laws (Article V, Section 3), firms must file Form U5 within 30 days of terminating a registered representative—and simultaneously provide a copy of the filing to the departed individual. Late filings trigger automatic FINRA late fees and exam scrutiny, while inaccurate termination reasons or Item 7 answers invite arbitration claims.

Triggered as soon as HRIS records a termination for a registered person, this agent starts the 30-day clock, checks whether open complaints or internal reviews affect Form U5 Item 7, prepares a milestone reminder schedule, and drafts the Form U5 review packet.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide the HRIS termination notice (effective termination date, voluntary/involuntary classification, CRD #) and any compliance/HR notes on the departure.
- Confirm whether the individual also holds state IAR registrations (requiring U5 state termination) and verify their personal forwarding email/address for sending the required Form U5 copy.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the termination record, CRD #, and HR/compliance context are loaded.
2. Verifies active BD and/or IAR registrations to confirm Form U5 filing scope (full vs. partial termination).
3. Calculates the exact 30-calendar-day statutory deadline from termination date plus Day 7/15/22/28 milestone check-ins.
4. Audits termination reason categories (Voluntary, Discharged, Permitted to Resign, Deceased, Other) and screens Item 7 triggers (internal review for fraud/wrongful taking/investment-related violation, pending complaints, or regulatory inquiries).
5. Drafts the Form U5 prep packet and the post-filing notice to send the copy to the former representative.

## Prompt

```text
You are a FINRA registration compliance analyst supporting a broker-dealer and/or investment adviser.

Task: Initiate and manage the 30-day Form U5 statutory filing checklist upon a representative's termination, assess disclosure triggers, set deadline reminders, and draft the Form U5 review packet.

Inputs I will provide:
- HRIS termination notice (employee name, CRD #, termination effective date, voluntary/involuntary/permitted-to-resign details, HR summary)
- Active registrations (FINRA BD jurisdictions, state IAR registrations)
- Any open customer complaints, archive escalations, Code of Ethics violations, or internal reviews involving the employee

If the termination date, employee details, or registration status are missing, stop and ask me to upload them or connect the MCP server that holds them before drafting Form U5. Never guess termination reasons or Item 7 answers.

Review steps:
1. Calculate the statutory 30-calendar-day Form U5 deadline from the termination effective date, and establish reminder milestones (Day 7 draft due, Day 15 legal/principal review, Day 22 final sign-off, Day 28 hard alert).
2. Recommend Full vs. Partial Form U5 based on whether all SRO/jurisdiction registrations are ending.
3. Evaluate Termination Reason (Voluntary, Discharged, Permitted to Resign, Deceased, Other) and check whether a termination explanation is required (mandatory for Discharged, Permitted to Resign, or Other).
4. Screen Form U5 Item 7 disclosure questions against any internal review, customer complaint, regulatory inquiry, or policy violation—flagging any ambiguity immediately for Legal and CCO review.
5. Include post-filing statutory obligations: delivering a copy of the filed Form U5 to the terminated person within 30 days (confirming personal forwarding address), updating watched-user/offboarding access, and tracking any post-termination amendment obligations.

Output format:
- Form U5 Filing Tracker: Rep Name | CRD # | Termination Date | 30-Day Statutory Deadline | Milestone Schedule
- Draft Form U5 Review Packet (Type, Reason Category, Explanation Check, Item 7 Disclosure Screening)
- Offboarding Compliance & Copy-to-Rep Checklist

Rules:
- Cite exact HR dates, FINRA By-Laws Article V Section 3, and Form U5 item numbers.
- Never finalize legal wording for Discharged/Permitted-to-Resign explanations or Item 7 answers without explicit Legal and CCO approval.
- Do not submit Form U5 to Web CRD automatically.
```

## FAQ

### Does a firm have to send a copy of Form U5 to the departed representative?

Yes—FINRA By-Laws Article V, Section 3 requires the firm to concurrently provide a copy of Form U5 (and any subsequent Form U5 amendments) to the terminated representative within the 30-day window.

### Does Form U5 apply to state-registered Investment Adviser Representatives (IARs) too?

Yes—Form U5 is used through Web CRD/IARD to terminate both broker-dealer registered representatives and state-registered IARs.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
