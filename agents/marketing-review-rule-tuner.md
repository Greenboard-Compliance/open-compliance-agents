---
title: Marketing review rule tuner
slug: marketing-review-rule-tuner
category: Marketing Review
summary: "Analyzes marketing review decisions, reviewer overrides, and manual reviewer comments from the past 30 days against the firm’s marketing review policy and checklist. Flags noisy checks with dismissal rates above 80% and recurring manual catches lacking coverage, and proposes cited rule updates for approval."
inputs:
  - "Your last 90 days of marketing review decisions, reviewer edits, and override comments"
  - "Your current marketing review rules, AI review prompts, or compliance checklist"
  - "Firm regulatory profile (SEC Marketing Rule 206(4)-1, FINRA Rule 2210, fund/product types)"
outputs:
  - "A prioritized list of proposed rule or checklist updates, each linked to the historical reviews that justify it"
  - A summary of noisy rules causing unnecessary flags vs. missed issues reviewers caught manually
  - Suggested updated wording for checklists and pre-submission guidance
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [marketing review, SEC Rule 206(4)-1, FINRA 2210, rule tuning, AI supervision]
featured: true
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Proposals only. A principal or Chief Compliance Officer must review and approve any change to marketing review rules or checklists.
---

## What it does

Automated marketing checklists and AI pre-screens quickly drift out of sync with how human compliance officers actually apply the SEC Marketing Rule and FINRA Rule 2210. Overly broad rules waste reviewer time on false positives, while recurring manual comments signal gaps in the checklist.

This agent studies your past 90 days of marketing review decisions and reviewer edits, identifies rules that reviewers consistently override alongside issues humans catch repeatedly that rules missed, and drafts precise, evidence-backed rule refinements.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export 60–90 days of marketing review logs showing automated/checklist flags alongside final human reviewer dispositions and comments.
- Include your current marketing review rules, lexicon, or reviewer checklist.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms both the historical marketing review decisions and the current rules/checklist are present.
2. Measures override rates per rule (flags dismissed by reviewers) and manual-catch frequency (edits reviewers added with no corresponding rule flag).
3. Clusters root causes—such as missing context exclusions, overly generic banned words, or evolving SEC Marketing Rule FAQ guidance.
4. Drafts specific before-and-after rule edits, exclusion criteria, or new checks backed by cited submission IDs.
5. Produces a change-log proposal ready for governance sign-off.

## Prompt

```text
You are a marketing compliance operations specialist at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Analyze historical marketing review decisions and reviewer comments to propose targeted refinements to the firm's marketing review rules and checklist.

Inputs I will provide:
- Last 90 days of marketing review submissions (flags triggered, human reviewer disposition, override rationale, manual reviewer comments)
- Current marketing review rules, banned-term lists, or compliance checklist
- Firm regulatory scope (SEC Rule 206(4)-1, FINRA Rule 2210, retail vs. institutional rules)

If either the review history or current rule set is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not guess rule behavior.

Review steps:
1. Evaluate each existing rule's signal-to-noise ratio by calculating how often reviewers uphold vs. override its flags.
2. Identify high-noise rules (>60% override rate) and analyze why reviewers cleared them (e.g., standard disclosure context, factual dates, educational metaphors).
3. Scan manual reviewer comments on submissions where no rule fired to find recurring unflagged compliance issues (e.g., missing net-of-fees alongside gross, stale performance periods, implied guarantees, missing third-party rating dates).
4. Draft concrete rule modifications: (a) narrow or add contextual exceptions to noisy rules, (b) add or sharpen rules for missed issues, and (c) suggest plain-English checklist updates for submitters.
5. Cite at least 2–3 representative submission IDs for every proposed rule change.

Output format:
- Tuning summary: reviews analyzed, overall override rate, top noisy rules, top missed patterns
- Proposed rule edits table: Rule ID/Name | Issue (Noise vs. Gap) | Override/Miss Rate | Current Rule | Proposed Rule Change | Supporting Submission IDs
- Recommended updates to the submitter pre-flight checklist

Rules:
- Cite exact submission IDs and reviewer comments behind every recommendation.
- Separate empirical disposition counts from proposed policy/rule judgments.
- Never relax a statutory requirement (e.g., Rule 206(4)-1 prohibitions) without highlighting the exact guardrail; all rule changes require human CCO/principal approval.
```

## FAQ

### How do we safely tune noisy marketing rules without creating compliance blind spots?

Instead of deleting a rule outright, narrow it with explicit contextual exceptions (for example, keeping "guarantee" flagged in client marketing while excluding direct quotes of FDIC insurance disclosures) and backtest against past escalations.

### How much history is ideal for rule tuning?

Ninety days of review dispositions usually gives enough volume across decks, social posts, and newsletters to distinguish genuine rule flaws from one-off edge cases.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
