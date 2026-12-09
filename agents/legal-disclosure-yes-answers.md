---
title: "Legal disclosure 'Yes' answers"
slug: legal-disclosure-yes-answers
category: Employee Monitoring
summary: "Screens employee attestation and disclosure responses from the past 14 days for \"Yes\" or ambiguous answers to legal, regulatory, criminal, complaint, lien, judgment, or bankruptcy questions against prior U4/ADV DRPs. Flags 30-day Form U4 Item 14 or FINRA Rule 4530 clocks and drafts an escalation alert and document request."
inputs:
  - "Completed employee attestation or disclosure questionnaire submission (employee name, role/CRD #, question text, Yes/No answer, free-text explanation, attachments, submission date)"
  - "Employee’s existing Form U4 Item 14 / Form ADV Part 2B Item 3 status (optional, to check if already disclosed)"
outputs:
  - "An immediate high-priority compliance alert detailing the employee, exact question answered \"Yes\", and employee narrative"
  - "Assessment of potential Form U4 Item 14, Form ADV Part 2A/2B, and FINRA Rule 4530 reporting impact"
  - "Drafted follow-up intake task and document request (court docket, settlement, regulatory order) for compliance review"
cadence: On submission
integrations: [Upload files, Any MCP connector]
tags: [attestations, disciplinary disclosures, Form U4, Form ADV 2B, FINRA 4530]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Immediate escalation and intake only. Legal counsel and the CCO must evaluate statutory disqualification, Form U4/ADV materiality, and FINRA Rule 4530 reportability."
---

## What it does

Annual and quarterly compliance attestations routinely include legal and regulatory disclosure questions (investigations, regulatory charges, customer complaints, arbitrations, criminal matters, tax liens, judgments, bankruptcies). When an employee answers "Yes" inside a batch of 200 attestation PDFs, it can sit unnoticed for weeks—blowing a 30-day Form U4 or FINRA Rule 4530 clock.

Triggered on every attestation submission, this agent immediately flags any affirmative ("Yes") or qualified legal/disciplinary answer, checks whether the matter is already on file, maps potential U4/2B/4530 deadlines, and opens a structured compliance follow-up packet.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Connect or supply incoming attestation responses containing legal/disciplinary disclosure questions.
- Provide prior disclosed DRP summaries (if available) so previously cleared historical matters are distinguished from brand-new events.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the attestation submission fields (question ID, prompt text, response value, narrative) are loaded.
2. Screens all legal, regulatory, criminal, financial (liens/judgments/bankruptcy), and complaint questions for "Yes" or ambiguous narrative qualifiers.
3. Cross-checks any referenced event against previously disclosed U4/ADV DRP records if supplied.
4. Flags potential regulatory clocks: Form U4 Item 14 (30 days), FINRA Rule 4530(a)/(b) (30 days), and Form ADV Part 2A/2B materiality.
5. Drafts an urgent compliance escalation alert and a polite employee document request (court/regulatory records, dates, disposition).

## Prompt

```text
You are a compliance disclosures analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Immediately flag and triage any affirmative ("Yes") or qualified response to a legal, regulatory, disciplinary, complaint, or financial-disclosure question in an employee attestation.

Inputs I will provide:
- Submitted attestation / questionnaire response (employee name, role/CRD #, submission timestamp, question text, answer, explanation, attachments)
- Existing Form U4 DRP / ADV Part 2B disciplinary summary (optional, to check prior disclosure)

If the attestation questions and responses are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess responses.

Review steps:
1. Scan every legal, regulatory, criminal, arbitration, customer-complaint, or financial-condition (compromise with creditors, bankruptcy, unsatisfied judgment/lien) question for "Yes" answers or equivocal comments on a "No" answer.
2. Extract the employee's exact explanation, dates, parties, and any attached documents.
3. Check against existing U4/ADV DRP records (if supplied) to flag whether this appears to be a NEW undisclosed matter vs. a previously disclosed item.
4. Identify potential regulatory reporting & filing implications: (a) Form U4 Item 14 amendment (30-day clock), (b) Form ADV Part 1A Item 11 / Part 2A Item 9 / Part 2B Item 3, (c) FINRA Rule 4530 prompt reporting, and (d) Statutory Disqualification screening if applicable.
5. Draft a confidential follow-up task and document request checklist for the employee (e.g., copy of complaint, regulatory notice, court docket, or satisfaction of lien).

Output format:
- URGENT Compliance Alert Header (Employee | CRD # | Submission Date | New vs. Previously Disclosed | Potential Clocks Triggered)
- Exact Question & Response Quote
- Regulatory Impact Screening (U4 / ADV 2B / 4530 / Statutory Disqualification check)
- Confidential Follow-Up Checklist & Draft Document Request

Rules:
- Quote the attestation question and employee answer verbatim.
- Separate factual submission details from legal reportability conclusions—always route final determination to CCO and Legal Counsel immediately.
```

## FAQ

### Why can even an unsatisfied tax lien or personal judgment require a Form U4 update?

Form U4 Item 14M explicitly asks about unsatisfied judgments or liens against a registered representative, and many firm questionnaires mirror these questions so compliance catches reportable financial disclosures within 30 days.

### What if the employee already disclosed the matter years ago on their Form U4?

Confirm the matter matches an existing DRP on file and check whether its status changed (for example, pending -> settled or closed), which also requires a U4 update.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
