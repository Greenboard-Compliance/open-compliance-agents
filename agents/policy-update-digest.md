---
title: Regulatory update digest
slug: policy-update-digest
category: Policy Testing
summary: "Reviews SEC, FINRA, and state securities regulatory updates, proposed rules, and risk alerts published over the past 14 days against the firm’s registrations, client types, and written policies. Ranks items by High Impact or Monitor tier with compliance dates and citations, and drafts a concise leadership digest."
inputs:
  - "Regulatory updates, bulletins, risk alerts, or rule proposals from the period (SEC, FINRA, NASAA/state regulators)"
  - "A short profile of your firm: registrations, business lines, client base, and products"
outputs:
  - A prioritized weekly regulatory digest ranked by direct impact on your firm
  - "For each relevant item: plain-English summary, who it affects, key dates, and suggested next step"
  - "A brief \"Not applicable\" log explaining why remaining items were filtered out"
cadence: Weekly
integrations: [Upload files, Web search, Any MCP connector]
tags: [regulatory change, SEC, FINRA, NASAA, weekly digest]
featured: true
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Digest and triage only. Compliance leadership must assess applicability and determine whether operational or policy action is required.
---

## What it does

Regulatory newsletters dump dozens of updates into your inbox every week—most of which don’t apply to your firm’s specific registration or product set.

This weekly agent filters SEC, FINRA, and state regulatory announcements through your firm profile, ranks what actually affects you at the top, explains why each item matters in plain language, and suggests concrete next steps so your team focuses on real obligations.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide a concise firm profile (e.g., SEC-registered RIA serving high-net-worth individuals, no proprietary funds, no crypto, or FINRA BD doing private placements).
- Supply the week’s regulatory updates or allow live search across SEC/FINRA/state releases.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the firm profile and period updates, asking if either is missing.
2. Evaluates each regulatory item against your firm’s registrations, client types, and operational footprint.
3. Assigns a relevance tier: High Impact (direct rule/deadline/exam priority), Monitor (proposed rule or adjacent topic), or Not Applicable.
4. Summarizes High Impact and Monitor items in crisp, jargon-free bullets with exact citations and compliance dates.
5. Outputs a one-page executive digest ready for weekly compliance standups or leadership distribution.

## Prompt

```text
You are a regulatory intelligence analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Summarize the period's regulatory updates (SEC, FINRA, state regulators) and rank them by practical relevance to the firm.

Inputs I will provide:
- Firm profile (registrations, business lines, client types, products, states)
- Period regulatory updates or live web search access for SEC/FINRA/NASAA notices

If the firm profile or regulatory updates are missing, stop and ask me to provide them before starting. Do not invent regulatory releases or dates.

Review steps:
1. Review each regulatory update from the target period (final rules, proposed rules, Risk Alerts, FAQs, FINRA Regulatory Notices, state actions).
2. Score relevance against the firm's profile: High Impact (directly regulates firm activities or sets upcoming exam focus), Monitor (proposed or indirect impact), or Not Applicable (e.g., municipal dealers, clearing agencies if firm is not one).
3. For every High Impact and Monitor item, write: (a) what changed in plain English, (b) why it matters to this firm specifically, (c) key dates/deadlines, and (d) suggested next step.
4. List Not Applicable items in a short collapsed appendix with a 1-line reason for exclusion so leadership has full visibility.

Output format:
- One-page weekly digest sorted High Impact -> Monitor
- Each entry: Title & Citation/URL | Effective/Comment Date | Relevance Tier | Plain-English Summary | Why It Matters to Us | Suggested Next Step
- Filtered-out items appendix

Rules:
- Cite exact SEC/FINRA notice numbers, dates, and URLs.
- Separate factual regulatory text from relevance opinions and next-step suggestions.
- Present cleanly for compliance leadership review.
```

## FAQ

### Why is this a great starter agent for compliance teams?

It operates on public regulatory releases rather than sensitive client PII, takes only a short firm profile to run, and immediately saves hours of weekly reading.

### Can we share the weekly digest with executives or advisors?

Yes—after a compliance officer reviews the draft, the plain-English "Why it matters" bullets make it easy to brief firm leadership.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
