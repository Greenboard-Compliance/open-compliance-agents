---
title: Vendor AI governance and data review
slug: vendor-ai-governance-review
category: Vendor Risk
summary: "Audits a vendor’s AI terms, DPA, privacy policy, security docs, and sub-processor list for model-training opt-outs, data retention, LLM routing, Reg S-P flow-down, and recordkeeping impact. Flags silent training rights, plan-tier traps, and unarchived AI outputs, and drafts vendor questions and usage guardrails for approval."
inputs:
  - "The vendor’s AI addendum, Terms of Service, Data Processing Addendum (DPA), privacy policy, security overview, and sub-processor list"
  - "Plan tier being evaluated (free, standard/pro, or enterprise) and proposed use case/data classification (public/internal, client PII, MNPI, advice, or marketing)"
  - "Your firm’s AI Acceptable Use Policy, information security standards, and SEC/FINRA recordkeeping requirements"
outputs:
  - "An AI risk assessment scorecard covering model training, prompt retention, sub-processor routing, Reg S-P flow-down, supervision, and recordkeeping"
  - "A verbatim clause-by-clause table flagging silent training rights, plan-tier gaps, and unapproved foundation-model sub-processors"
  - "Numbered vendor follow-up questions and draft conditional acceptable-use guardrails for employees"
cadence: Per vendor
integrations: [Upload files, Any MCP connector]
tags: [AI governance, vendor risk, LLM, model training, Reg S-P, recordkeeping]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-10
status: published
guardrails: Assessment and drafting only. Compliance, information security, and legal counsel must verify vendor representations and approve any AI tool before firm personnel enter client or confidential data.
---

## What it does

Nearly every SaaS vendor used by an RIA or broker-dealer—CRMs, meeting notetakers, portfolio platforms, document editors, and research tools—now embeds generative AI features. Standard vendor DDQs rarely catch the clauses that create real regulatory exposure: opt-out-only model training, tier-dependent privacy promises, 30-day abuse-monitoring prompt logs, silent routing to third-party LLM sub-processors, and unarchived AI-generated client communications.

This agent reviews a vendor’s AI terms, DPA, security documentation, and sub-processor list against your plan tier, use case, and regulatory obligations (SEC Rule 204-2, Exchange Act Rule 17a-4, FINRA Rules 4511 and 3110, SEC Rule 206(4)-7, and Reg S-P)—flagging hidden data-use traps and drafting vendor follow-up questions and usage guardrails before rollout.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Collect the vendor’s AI addendum or product terms, DPA, privacy policy, security overview, and sub-processor list, noting the exact plan tier your firm plans to buy.
- Define the workflow, data types entering the tool (meeting recordings, client notes, marketing drafts, research), and whether the firm plans to market the AI capability externally.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance, legal, and infosec reviewers responsible for approving the tool and setting acceptable-use conditions.

## How it works

1. Confirms the vendor’s AI/privacy/contract documents, plan tier, and intended firm use case are provided before evaluating.
2. Audits model-training and data-reuse terms for opt-out-only defaults, plan-tier restrictions, and "service improvement" or human-review loopholes.
3. Inspects prompt/output retention (zero data retention vs. abuse-monitoring caches), tenant isolation, third-party LLM sub-processors, and Reg S-P 72-hour breach flow-down.
4. Evaluates financial-services regulatory fit: books-and-records capture (SEC Rule 204-2(a)(7), Exchange Act Rule 17a-4(b)(4)/(f), FINRA Rule 4511), supervision (SEC Rule 206(4)-7 / FINRA Rule 3110), and external AI-washing risk (SEC Rule 206(4)-1 / FINRA Rule 2210).
5. Produces a cited AI risk memo, vendor follow-up questions, and conditional acceptable-use guardrails.

## Prompt

```text
You are a compliance and AI-governance risk analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Review a vendor's AI terms, DPA, privacy policy, security documentation, and sub-processor list for a proposed firm use case and produce a cited AI risk assessment, vendor follow-up questions, and employee usage guardrails.

Inputs I will provide:
- Vendor AI addendum, Terms of Service, DPA, privacy policy, security/trust docs, and sub-processor list
- Plan tier being evaluated (e.g., free, standard/pro, enterprise)
- Proposed firm use case, data sensitivity (internal, client PII, MNPI, advice, marketing), and whether the AI capability will be marketed externally
- Firm AI Acceptable Use Policy and recordkeeping standards (optional)

If the vendor's AI/privacy terms or proposed use case are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Never assume a vendor prohibits model training unless the supplied text states it for the firm's plan tier.

Review steps:
1. Model Training & Data-Use Rights: verify whether inputs, files, outputs, and feedback are excluded from training or fine-tuning models. Flag opt-out-only defaults, tier-dependent protections (e.g., no-training only on Enterprise), or broad "product improvement" clauses allowing human prompt review.
2. Retention, ZDR & Isolation: identify prompt, file, embedding, and output retention windows at both the vendor and its underlying LLM sub-processors (including abuse-monitoring logs), plus encryption, tenant isolation, SSO, and termination deletion guarantees.
3. Sub-Processors & Reg S-P Flow-Down: inventory all named AI/LLM sub-processors, flag unilateral sub-processor changes without notice/objection rights, and check whether Reg S-P (17 CFR 248.30(a)(5)) safeguards and 72-hour breach-notification obligations flow down to underlying LLM sub-processors.
4. Regulatory Fit:
   - Recordkeeping: flag if the tool creates or summarizes business/advisory/marketing communications without archival export (SEC Rule 204-2(a)(7) for enumerated RIA categories; Exchange Act Rule 17a-4(b)(4)/(f) and FINRA Rule 4511 for BDs).
   - Supervision & AI-Washing: flag autonomous or client-facing outputs lacking human review under SEC Rule 206(4)-7 and FINRA Rule 3110 (technology-neutral AI supervision), and flag AI-washing substantiation risk under SEC Rule 206(4)-1 / FINRA Rule 2210 if the firm markets the AI capability to clients.
5. Disposition & Guardrails: recommend Approve with Standard Controls, Conditional Approval (listing prerequisites), or Do Not Approve for Sensitive Data, with numbered vendor questions and employee guardrails.

Output format:
- AI Governance Summary: Vendor & Plan Tier | Use Case & Data Sensitivity | Recommended Disposition | Key Blockers
- Clause-by-Clause Control Matrix: Control Area | Status (Met / Conditional / Gap / Silent) | Exact Document & Section Cited | Risk Analysis
- Underlying AI Sub-Processor List + Numbered Vendor Follow-Up Questions
- Draft Acceptable-Use Guardrails for Employees (if conditional)

Rules:
- Cite exact document titles, sections, and verbatim quotes; label any silent topic "Not Addressed in Supplied Terms."
- Separate contractual facts from compliance risk judgment.
- Never approve an AI tool or waive policy restrictions; route all findings to Compliance, Infosec, and Legal.
```

## FAQ

### How does this complement the general Vendor diligence questionnaire review agent?

Use `vendor-diligence-review` for full onboarding DDQ and SOC 2 evaluations, and use this agent as a focused deep dive for standalone AI tools or existing SaaS vendors turning on embedded generative AI features.

### Why check the plan tier when reviewing a vendor’s AI terms?

Many SaaS and AI vendors prohibit model training and provide zero-data-retention APIs only on Enterprise plans while retaining training or human-review rights on free or standard tiers.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
