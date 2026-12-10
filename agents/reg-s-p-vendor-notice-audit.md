---
title: Reg S-P vendor breach-notice audit
slug: reg-s-p-vendor-notice-audit
category: Vendor Risk
summary: "Audits service-provider agreements, DPAs, and security exhibits against amended SEC Regulation S-P oversight rules and the 72-hour breach-notification standard. Flags missing, vague, or delayed notice clauses, sub-processor gaps, and weak safeguard or disposal terms, and drafts redlines or compensating oversight steps for legal review."
inputs:
  - "Vendor agreements, Data Processing Addenda (DPAs), security schedules, or master service agreements for in-scope service providers"
  - "Service scope and whether the vendor receives, maintains, processes, or accesses customer information"
  - "Your firm’s Regulation S-P Incident Response Plan and preferred contract amendment template (optional)"
outputs:
  - "A clause-by-clause Reg S-P matrix comparing each vendor contract against 17 CFR 248.30(a)(5) oversight, 72-hour notice, safeguard, and disposal expectations"
  - "A prioritized gap summary distinguishing explicit 72-hour gaps from ambiguous triggers (such as 'without undue delay' or post-investigation clocks)"
  - "Conditional draft redline clauses, vendor amendment outreach, or compensating monitoring recommendations where gaps exist"
cadence: On demand
integrations: [Upload files, Any MCP connector]
tags: [Reg S-P, vendor risk, 72-hour notice, service provider, DPA, cybersecurity]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-10
status: published
guardrails: Contract screening and drafting only. Legal counsel and the CCO must review all contractual interpretations, oversight determinations, and vendor amendment outreach before sending.
---

## What it does

Amended SEC Regulation S-P (`17 CFR 248.30(a)(5)`) requires covered institutions—RIAs, broker-dealers, investment companies, funding portals, and transfer agents—to maintain written policies and procedures reasonably designed to oversee service providers, ensuring they protect customer information and notify the firm as soon as possible, and **no later than 72 hours**, after becoming aware that a breach in security has occurred resulting in unauthorized access to a customer information system maintained by the service provider.

While the SEC declined to mandate written contracts in the final rule, contractual 72-hour notice terms remain the primary way firms enforce and evidence oversight during exams—and legacy SaaS agreements routinely say "5 business days," "without undue delay," or start the clock only after investigation. This agent audits agreements clause by clause, isolates loopholes with verbatim citations, and drafts targeted redlines or compensating oversight steps for legal review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Gather the executed MSA, DPA, and security addendum for each vendor that receives, maintains, processes, or is permitted access to customer information (custodians, CRM, portfolio accounting, archiving, cloud, or reporting providers).
- Confirm the vendor’s service-provider scope under `17 CFR 248.30(d)(10)` and attach your firm’s standard Reg S-P addendum if available.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the legal counsel and compliance officer responsible for approving redlines, compensating controls, and vendor outreach.

## How it works

1. Confirms the vendor contract documents and customer-information access scope are loaded before evaluating.
2. Extracts exact incident-notification deadlines, trigger definitions ("awareness" vs. "confirmation"), and scope (unauthorized access to a customer information system maintained by the service provider).
3. Audits supporting Reg S-P terms: safeguard commitments (`248.30(a)(5)`), cooperation with the firm’s 30-day customer-notice clock for sensitive customer information (`248.30(a)(4)`), delegation terms (`248.30(a)(5)(ii)-(iii)`), sub-processor flow-down, disposal (`248.30(b)`), and recordkeeping (`248.30(c)`).
4. Scores each agreement (Aligned / Partial / Gap / Silent) and highlights clock-delaying loopholes.
5. Where gaps exist, drafts conditional redline clauses, a vendor amendment request email, and compensating due-diligence/monitoring options if the vendor refuses redlines.

## Prompt

```text
You are a compliance and vendor-contract analyst supporting an SEC-registered covered institution under amended SEC Regulation S-P (17 CFR 248.30).

Task: Audit service-provider agreements (MSA, DPA, security schedule) against amended Regulation S-P service-provider oversight and 72-hour breach-notification standards, flag gaps, and draft conditional redlines or compensating oversight options.

Inputs I will provide:
- Executed or draft vendor agreements (MSA, DPA, Information Security Schedule, SLA)
- Vendor service scope and types of customer information received, maintained, processed, or accessed
- Firm standard Reg S-P addendum or Incident Response Plan criteria (optional)

If the vendor agreement or security/DPA terms are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Never assume an unseen exhibit contains an aligned clause.

Review steps:
1. Service-Provider Scope (248.30(d)(10)): confirm whether the vendor accesses "customer information" directly for the firm. Note that 248.30(a)(5)(i) requires written oversight policies and procedures (due diligence and monitoring) rather than strictly mandating a written contract, though contractual terms are the primary mechanism to evidence compliance.
2. 72-Hour Notice Timing & Trigger (248.30(a)(5)(i)(B)): extract verbatim deadline and trigger text. Flag as Gap or Partial if notice exceeds 72 hours, uses vague phrasing ("without undue delay", "promptly"), delays the clock until after investigation/confirmation, or limits notice to confirmed exfiltration rather than unauthorized access to a customer information system maintained by the service provider.
3. Incident Cooperation & Customer Notice Delegation (248.30(a)(4), (a)(5)(ii)-(iii)): check whether the vendor must provide timely scope updates and cooperation supporting the firm's 30-day notice clock for unauthorized access to sensitive customer information, whether direct vendor outreach to firm clients is restricted, and—if customer notice is delegated by written agreement—flag that legal responsibility stays with the firm.
4. Safeguards, Sub-Processors, Disposal & Audit (248.30(a)(5), (b), (c)): check written safeguard commitments, sub-processor flow-down and notice rights, SOC 2/audit delivery rights, and secure return or disposal of consumer and customer information upon termination.
5. Conditional Remediation: ONLY for agreements rated Gap, Partial, or Silent, draft concise Reg S-P redline language, a short vendor amendment email, and compensating oversight/monitoring steps (or CCO/legal risk escalation) if a large vendor declines contract edits.

Output format:
- Executive Audit Summary: Vendor(s) | Overall Readiness (Aligned / Amendment or Compensating Oversight Needed / High-Priority Gap) | 72-Hour Clause Verdict
- Clause-by-Clause Matrix: Reg S-P Area | Contract Section & Verbatim Excerpt | Status (Aligned / Partial / Gap / Silent) | Specific Risk or Loophole
- Conditional Remediation Pack (include only if Gap/Partial/Silent items exist): Draft Amendment Clauses (DRAFT FOR LEGAL REVIEW), Vendor Outreach Email, and Compensating Oversight Options

Rules:
- Quote exact section numbers, page numbers, and verbatim contract text for every finding.
- Distinguish regulatory oversight requirements (248.30(a)(5)) from contractual best practices.
- Never present redlines as legal advice or contact vendors without legal counsel and CCO approval.
```

## FAQ

### Does amended Reg S-P legally require a written contract with a 72-hour clause?

In the May 2024 final rule, the SEC removed the proposed written-contract mandate and instead requires written oversight policies and procedures (including due diligence and monitoring) reasonably designed to ensure service providers protect customer information and provide 72-hour notice. Contractual 72-hour clauses remain the standard way to enforce and evidence oversight—and where a vendor refuses redlines, firms must document compensating due diligence, monitoring, or risk acceptance.

### Which vendors are in scope under amended Regulation S-P?

Under `17 CFR 248.30(d)(10)`, any service provider (including affiliates) that receives, maintains, processes, or is otherwise permitted access to "customer information" through providing services directly to the covered institution is in scope—not purely administrative vendors with no customer-information access.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
