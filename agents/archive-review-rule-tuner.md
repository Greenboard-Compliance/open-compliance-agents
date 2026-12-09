---
title: Archive and content review rule tuner
slug: archive-review-rule-tuner
category: Recordkeeping
summary: "Analyzes cleared and escalated communications archive flags from the past 30 days by rule and channel to measure false-positive dismissal rates and missed risk patterns. Flags rules with dismissal rates above 80% alongside recurring escalated themes, and proposes targeted rule refinements for approval."
inputs:
  - "Messages flagged by your communications archive lexicon or AI surveillance rules, with reviewer dispositions and notes"
  - "Your current lexicon terms, proximity rules, and AI surveillance prompts"
  - Firm supervision policy and high-risk communication categories (optional)
outputs:
  - A ranked list of high-false-positive lexicon terms and AI rules with specific tuning changes
  - Patterns reviewers escalated manually that current surveillance rules failed to catch
  - A governance change-log ready for principal sign-off and lexicon testing
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [communications surveillance, lexicon tuning, FINRA 3110, SEC, archiving]
featured: true
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Recommendations only. A supervising principal or CCO must test and approve any lexicon, threshold, or AI surveillance rule change before deployment."
---

## What it does

Legacy keyword lexicons ("guarantee", "promise", "risk-free", "best") flood supervision queues with false positives like email disclaimers, sports metaphors, and out-of-office auto-replies, burying genuine compliance risks.

This agent audits your archive flag history and reviewer dispositions to measure true-positive vs. false-positive rates rule by rule, proposes contextual exclusions or AI prompt refinements for the noisiest rules, and highlights escalated issues your current rules missed.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export 30–90 days of flagged communications showing which rule fired, the reviewer’s final disposition (cleared vs. escalated), and reviewer notes.
- Include your active lexicon rules, exclusion lists, and AI surveillance rule descriptions.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies flagged message logs and active rule definitions are loaded.
2. Computes volume and false-positive (cleared without action) rate for every lexicon term and AI rule.
3. Samples cleared messages on the top noisy rules to identify recurring benign contexts (e.g., email signature disclaimers, standard trade confirmations, internal IT tickets).
4. Reviews escalated items to find risk themes where rules fired weakly or failed to fire.
5. Drafts concrete rule edits (exclusions, proximity/channel scoping, AI prompt clarifications) with before/after impact estimates.

## Prompt

```text
You are a communications surveillance governance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit communications archive flag dispositions to reduce false positives on noisy lexicon/AI rules and close detection gaps on escalated risks.

Inputs I will provide:
- Flagged message dispositions (message ID, channel, rule/lexicon triggered, reviewer disposition, escalation notes, excerpt)
- Active surveillance lexicon terms, exclusion filters, and AI rule definitions

If either the flagged message dispositions or active rule definitions are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not fabricate metrics.

Review steps:
1. Calculate per-rule volume, escalation rate, and false-positive rate (cleared with no action). Rank the top 15 noisiest rules by total false-positive hours/count.
2. For each noisy rule, group the cleared false positives by root cause (e.g., boilerplate legal footers, standard industry terminology, internal operational chatter, auto-replies).
3. Draft targeted tuning recommendations for each noisy rule (e.g., strip signature blocks before matching, require proximity to performance/product terms, exclude specific safe phrases, or tighten AI rule criteria) while explicitly noting any residual blind-spot risk.
4. Inspect escalated or manually flagged messages to identify patterns not well covered by existing rules (e.g., emerging off-channel app names, subtle complaint phrasing, unapproved crypto/AI pitches).
5. Propose a lexicon/rule governance test plan before any change goes live.

Output format:
- Executive tuning summary: total flags analyzed, overall false-positive rate, estimated noise reduction from proposed edits
- Ranked noisy rules table: Rule Name | Total Flags | % Cleared | Top False-Positive Causes | Proposed Tuning Edit | Blind-Spot Check
- Coverage gaps & new rule candidates (citing escalated message IDs)
- Governance sign-off & backtest checklist

Rules:
- Cite exact rule names, aggregate counts, and representative message IDs behind every proposal.
- Separate empirical disposition statistics from proposed rule logic.
- Never weaken surveillance for statutory risks (insider trading, bribery, off-channel, customer complaints) without adding compensating controls and documenting principal approval.
```

## FAQ

### What should be documented when modifying a surveillance lexicon under FINRA Rule 3110?

Keep a dated change log showing the baseline false-positive metrics, the exact rule modification, backtesting results confirming true positives were still caught, and the supervising principal’s written approval.

### Why do email disclaimers cause so many false positives?

Standard compliance footers often contain words like "guarantee," "solicitation," or "confidential"—stripping or ignoring signature/disclaimer blocks eliminates large volumes of noise safely.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
