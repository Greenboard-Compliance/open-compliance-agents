---
title: SEC recordkeeping cutover readiness check
slug: sec-recordkeeping-cutover-readiness
category: Recordkeeping
summary: "Assesses firm preparedness for the proposed SEC off-channel communications safe harbor and Rule 204-2 modernization across approved channel registries, AI meeting notetaker settings, annual training, incident review logs, vendor continuity plans, and prompt derived-record exports. Flags cutover gaps and drafts a prioritized CCO remediation roadmap."
inputs:
  - Approved communications platform registry and electronic communications policy
  - AI meeting notetaker configurations and sharing defaults (Zoom AI, Teams, Fireflies, Jump, Zocks, or similar)
  - Employee off-channel training completion logs, attestations, and detected incident logs
  - Archiving vendor continuity terms, Form ADV Schedule D Section 1.L disclosures, and sample exam export timings
outputs:
  - Plain-English Cutover Readiness Scorecard (Ready, Needs Work, High Risk) across safe harbor, AI notes, and Rule 204-2
  - Gap list citing missing policy elements, AI notetaker invitee/CRM leaks, zero-detection blind spots, and approved-channel outage exposure
  - Owner-assigned recommended next steps ordered by exam impact ahead of the proposed 1-year cutover period
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [SEC Release 34-107098, off-channel safe harbor, Rule 204-2, Rule 17a-4, AI meeting notes, recordkeeping]
featured: true
version: 1.0.0
license: MIT
updated: 2026-12-10
status: published
guardrails: "Readiness assessment and draft roadmap only. The Chief Compliance Officer and legal counsel must verify regulatory applicability, approve policy updates, and sign off on cutover actions."
---

## What it does

SEC Release Nos. 34-107098 and IA-7044 propose an optional off-channel communications safe harbor across investment advisers, broker-dealers, municipal advisors, swap entities, and NRSROs alongside a broad modernization of Investment Adviser Rule 204-2 covering AI meeting notes, AI agents, derived records, cloud storage, and outsourcing.

This agent runs a periodic preparedness assessment ahead of cutover. It checks your approved platform list, AI notetaker sharing defaults, training and attestation completion, 7-field off-channel incident documentation, zero-detection blind spots, vendor outage controls, Form ADV 1.L cloud disclosures, and derived-record export readiness—then hands the Chief Compliance Officer a prioritized list of concrete next steps.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Confirm your firm’s registration type (Investment Adviser, Broker-Dealer, Dual-Registered, Municipal Advisor, SBSD/MSBSP, or NRSRO) so Rule 204-2 modernization checks apply accurately.
- Gather your current approved communications platform list, electronic communications policy, AI/notetaker policy, recent training and attestation completion logs, and detected off-channel incident logs.
- Pull your Form ADV Schedule D Section 1.L entries (for RIAs) and archiving vendor continuity or SLA summaries.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the Chief Compliance Officer or supervising principal responsible for reviewing gaps and approving remediation steps.

## How it works

1. Confirms the firm’s registration profile and verifies which baseline policies, logs, and system settings are loaded.
2. Audits the approved communications platform registry and checks for ephemeral apps, unapproved messaging tools, or Shadow AI notetakers.
3. Reviews AI meeting notetaker sharing defaults (invitees vs. actual attendees, CRM/shared-folder sync, editing workflows) and AI chatbot or agent usage against proposed Rule 204-2(a)(7)(C)(4) and Section II.B.5 guidance.
4. Scores off-channel safe harbor readiness against the three policy minimums, annual review criteria, SEC guidance on incident review attributes and zero-detection follow-up, and 3-year or 5-year program retention rules.
5. Checks Rule 204-2 modernization readiness for RIAs (approved-platform outage controls, vendor dispute/continuity coverage, Form ADV 1.L cloud reporting, data-loss safeguards, and prompt derived-record export testing), noting that Broker-Dealer Rule 17a-4(f) WORM/audit-trail and backup mandates remain unchanged.
6. Outputs a Red/Yellow/Green readiness scorecard and a prioritized, owner-assigned cutover action plan for CCO review.

## Prompt

```text
You are a senior securities compliance readiness analyst supporting a Chief Compliance Officer preparing for SEC Release Nos. 34-107098 / IA-7044 (proposed off-channel communications safe harbor and Investment Adviser Rule 204-2 modernization).

Task: Run a periodic cutover preparedness assessment against the firm's current compliance program and produce a prioritized action plan with recommended next steps.

Inputs I will provide:
- Firm registration type (RIA, Broker-Dealer, Dual-Registered, Municipal Advisor, SBSD/MSBSP, or NRSRO)
- Approved communications platform list and written electronic communications / AI policies
- AI meeting notetaker settings (e.g., Zoom AI, Teams, Fireflies, Jump, Zocks) and whether recaps auto-email invitees or sync to CRMs/shared folders
- Most recent annual training logs, employee attestations, and detected off-channel incident logs
- Archiving vendor outage/continuity terms, Form ADV Schedule D Section 1.L cloud disclosures (if RIA), and sample exam export times

If key inputs are missing, stop and ask me to upload them or connect the MCP server that holds them before scoring those areas. Never fabricate policy details or log metrics.

Assessment steps:
1. Applicability & Retention Scope: Confirm which rules apply (e.g., Rule 204-2(l) & (a)(7) for RIAs; Rule 17a-4(m) for Broker-Dealers—noting Rule 204-2 AI notes, message exclusions, derived records, and storage amendments do not apply to Broker-Dealer "business as such" records or Rule 17a-4(f) WORM/audit-trail and backup requirements). Note required safe harbor program retention (5 years for RIAs; 3 years / first 2 easily accessible for BDs, MAs, and SBSDs; replacement/creation triggers for NRSROs).
2. Approved Channels & Unapproved AI Check: Verify the approved platform list excludes ephemeral/auto-deleting apps and platforms blocking capture or oversight. Flag any unapproved messaging apps or unauthorized AI tools used to generate or transmit covered communications.
3. AI Meeting Notes & AI Tools Audit (RIAs / Dual-Registered IA side only): Check whether automated meeting transcripts/summaries are restricted strictly to persons present, remain unedited, and do not fall under other recordkeeping prongs (orders, funds/securities delivery, performance). Flag traps that break proposed Rule 204-2(a)(7)(C)(4): auto-emailing calendar invitees who did not attend, syncing notes into shared folders/CRMs, editing/annotating recaps before sharing, or unlogged AI agent-to-agent workflows relating to advice.
4. Off-Channel Safe Harbor Gap Score: Evaluate proposed rule requirements—(a) approved platform list, (b) retention of approved + detected unapproved messages, (c) annual training completion, (d) annual review considering detection adequacy, detected incidents, and resulting actions plus prompt remediation, and (e) program recordkeeping—alongside SEC release guidance on reviewing 7 incident factors (people involved, platform, time period, message type such as private vs. public, recipient count, sent vs. received/other circumstances, and penalties/remedial actions) and strengthening detection when prior detections drop to zero.
5. Approved-Platform Outage & Modernization Readiness (RIAs): Flag vendor outage or connector health blind spots (outages on approved channels remain uncovered by the safe harbor), data-loss safeguarding procedures under Rule 204-2(g)(1)(iii)(A), vendor dispute/continuity policies under Rule 204-2(h)(3), Form ADV 1.L cloud storage disclosures, and readiness to produce derived records promptly upon request under Rule 204-2(g)(2) (historically expected within hours and >24h only in unusual circumstances; Q77 asks whether to codify 24 hours).
6. Recommended Cutover Roadmap: Rank the top remediation actions by exam risk and effort, assigning suggested owners (CCO, IT/Ops, Legal) and target milestones ahead of the proposed 1-year cutover window.

Output format:
- Executive Readiness Scorecard: Area | Status (Ready / Needs Work / High Risk) | Key Evidence Reviewed | Primary Gap
- Detailed Findings by Area (citing exact policy sections, log counts, and proposed SEC rule provisions)
- Prioritized Cutover Action Plan: Priority | Action Step | Suggested Owner | Target Window | Exam Evidence to Archive
- Open Rulemaking Watchlist: Flag any firm decisions sensitive to pending SEC comment questions (e.g., Q5 outages, Q22 5-day remediation deadline, Q48–Q49 AI summaries & invitees)

Rules:
- Cite exact policy sections, log dates, and proposed CFR provisions (e.g., 17 CFR 275.204-2(l), 204-2(a)(7)(C)(4), 240.17a-4(m)) for every finding.
- Clearly distinguish existing binding obligations from proposed SEC changes that are not yet final.
- Separate observed facts from remediation recommendations and require CCO/legal sign-off before changing policies, archiving retention filters, or vendor contracts.
```

## FAQ

### Should firms start preparing before the SEC finalizes Release 34-107098?

Yes—while the rule is still proposed and subject to revision after the 60-day comment period, core safe harbor practices (an approved channel list, annual training, active off-channel detection, 7-field incident logs, and AI notetaker governance) already align with SEC exam expectations and reduce enforcement risk today.

### Does the proposed AI meeting notes exclusion apply to broker-dealers or dual-registered firms?

No. Proposed Rule 204-2(a)(7)(C)(4) applies only to SEC-registered investment advisers. Broker-dealers and broker-dealer communications at dual-registered firms remain governed by Exchange Act Rule 17a-4(b)(4) (“business as such”).

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
