---
title: Vendor diligence questionnaire review
slug: vendor-diligence-review
category: Vendor Risk
summary: "Reviews a vendor’s due diligence questionnaire, SOC 2 report, and security policies against firm diligence standards and Regulation S-P requirements. Flags DDQ-to-SOC-2 contradictions, audit exceptions, and required customer controls, suggests a risk tier, and drafts vendor follow-up questions."
inputs:
  - "The vendor’s completed due diligence questionnaire (DDQ) and supporting attachments (SOC 2 Type II, ISO 27001, policies, DPA)"
  - "Your firm’s third-party diligence standards, risk-tier rubric, and required security/privacy controls"
  - "Intended scope of services and types of data the vendor will access (e.g., client PII, trading, communications)"
outputs:
  - "A structured risk summary highlighting control gaps, SOC 2 exceptions, and incomplete questionnaire answers"
  - Targeted follow-up questions ready to send to the vendor
  - A suggested initial risk tier with supporting rationale
cadence: Per vendor
integrations: [Upload files, Any MCP connector]
tags: [vendor diligence, DDQ, SOC 2, Reg S-P, SEC, FINRA]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Drafts only. A qualified compliance or information security reviewer must verify control assessments and approve onboarding.
---

## What it does

Onboarding a new technology or compliance vendor means reviewing dense questionnaires, SOC 2 Type II exception tables, complementary user entity controls (CUECs), and data processing terms under tight business timelines.

This agent systematically compares a vendor’s completed DDQ and supporting evidence against your firm’s diligence standards—checking encryption, access controls, incident response under Reg S-P, business continuity, sub-processors, and AI/data-training terms—and produces an actionable risk memo and vendor follow-up list.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Collect the vendor’s DDQ response, latest SOC 2 / ISO report, privacy/AI policy, and draft contract or DPA.
- Confirm the data classification (client PII, MNPI, firm books and records, or internal only) for the proposed engagement.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the DDQ, supporting artifacts, and firm diligence standards are loaded before analyzing.
2. Checks every control domain for completeness, contradictions between the DDQ and SOC 2 report, and missing Reg S-P / recordkeeping commitments.
3. Extracts SOC 2 testing exceptions, qualified opinions, and CUECs that your firm must implement internally.
4. Suggests an initial risk tier based on data sensitivity, operational criticality, and control posture.
5. Drafts concise, numbered follow-up questions for the vendor and an onboarding review summary.

## Prompt

```text
You are a compliance and third-party risk analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Review a prospective or existing vendor's due diligence questionnaire (DDQ) and supporting security/compliance documents against the firm's diligence standards.

Inputs I will provide:
- Completed vendor DDQ and attachments (SOC 2 Type II report, ISO 27001 certificate, security/privacy/AI policies, DPA)
- Firm diligence standards and risk-tier criteria
- Proposed service scope and data types accessed (e.g., client PII, communications archive, portfolio data)

If the DDQ or firm standards are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess missing answers.

Review steps:
1. Check completeness of the DDQ and cross-check answers against the SOC 2 report, policies, and DPA for inconsistencies (e.g., claiming MFA everywhere while SOC 2 notes exceptions, or unclear AI training opt-outs).
2. Assess core domains: access control & MFA, encryption in transit/at rest, incident response & Reg S-P breach notification timing, BCP/DR testing, sub-processors/fourth-party risk, data retention/deletion, and regulatory recordkeeping support.
3. Extract any SOC 2 Type II testing exceptions, carve-outs, or Complementary User Entity Controls (CUECs) the firm would need to own.
4. Recommend an initial risk tier (Critical, High, Medium, Low) with explicit justification tied to data sensitivity and operational dependency.
5. Draft clear, specific follow-up questions for the vendor covering every gap, vague answer, or contradiction.

Output format:
- Executive diligence summary and suggested risk tier
- Control assessment table: Domain | Status (Met / Partial / Gap / Missing) | Evidence Cited | Notes
- SOC 2 exceptions and firm-owned CUECs
- Numbered follow-up questions ready to send to the vendor

Rules:
- Cite exact page numbers, section headers, or question IDs from the vendor's documents.
- Separate observed document facts from compliance risk judgment.
- Never approve a vendor or waive a control requirement on your own; flag all decisions for compliance and infosec sign-off.
```

## FAQ

### What should I look for in a vendor’s AI or data-use terms?

Verify that the vendor contractually prohibits training public or shared foundation models on your firm’s or clients’ data and clarifies data retention windows.

### What are Complementary User Entity Controls (CUECs)?

CUECs are security responsibilities listed in a vendor’s SOC 2 report that the customer must implement (such as enforcing SSO, managing user deprovisioning, or configuring audit logs) for the vendor’s controls to operate effectively.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
