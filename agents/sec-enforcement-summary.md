---
title: SEC enforcement summary
slug: sec-enforcement-summary
category: Policy Testing
summary: "Screens SEC and FINRA enforcement orders published over the past 30 days relevant to the firm’s business model, extracting rules violated, control failures, and sanctions while filtering out unrelated sectors. Translates each relevant order into concrete internal control questions in an executive briefing memo."
inputs:
  - "Recent SEC litigation releases, administrative proceedings, or FINRA disciplinary actions (or web search access)"
  - "Your firm’s profile (business lines, products, retail/private funds, custody, social media, AI usage)"
  - Date range (typically prior calendar month)
outputs:
  - A curated monthly digest filtering out irrelevant cases and highlighting actions applicable to your business model
  - "For each action: violated rules, factual breakdown, penalty, and specific control takeaways"
  - A review-ready compliance file memo documenting regulatory awareness
cadence: Monthly
integrations: [Upload files, Web search, Any MCP connector]
tags: [SEC enforcement, FINRA disciplinary, regulatory change, annual review]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Briefing and educational summary only. Compliance leadership must decide whether any takeaway warrants internal testing or policy revision.
---

## What it does

Reading dozens of SEC administrative orders and FINRA AWCs every month takes hours, and most orders apply to business lines your firm does not operate (e.g., municipal underwriting or penny-stock market making).

Every month, this agent filters enforcement releases against your firm’s exact registration and business model, summarizes the fact patterns, cited rules, and sanctions in plain English, and files a concise briefing memo for compliance review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide a 1-paragraph firm profile listing registrations, client types, products, and third-party arrangements.
- Supply the month’s enforcement feed or confirm web search access to SEC/FINRA releases.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the firm profile and review month, asking for missing enforcement sources if web search is unavailable.
2. Screens the period’s SEC and FINRA enforcement releases and excludes non-applicable sectors (noting excluded topics briefly).
3. Extracts for each relevant case: respondent type, date, order number, rules violated, core misconduct/control failure, and monetary/undertaking sanctions.
4. Translates each order into 2–3 concrete "What this means for us" control questions.
5. Formats a clean monthly briefing memo ready for CCO review and archival.

## Prompt

```text
You are a regulatory intelligence analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Summarize the prior month's SEC and FINRA enforcement actions relevant to the firm's business model into a concise, review-ready compliance memo.

Inputs I will provide:
- Firm profile (RIA / BD / private fund / dual-registered, retail vs. institutional, key products and channels)
- Review period (prior calendar month)
- SEC/FINRA enforcement releases or live web search access

If the firm profile or enforcement source access is missing, stop and ask me to provide it before starting. Do not invent case citations or penalties.

Review steps:
1. Gather SEC administrative proceedings / litigation releases and FINRA disciplinary actions (AWCs) published in the target month.
2. Filter to actions relevant to the firm's business model and common cross-industry compliance priorities (e.g., Marketing Rule, off-channel comms, fees/conflicts, custody, Form ADV, Code of Ethics/personal trading, Reg BI, cybersecurity/Reg S-P, AML).
3. For each relevant action, extract: case name & release/docket number, publication date, firm type, rules cited, concise summary of what failed, and sanctions/undertakings.
4. Highlight recurring enforcement themes for the month and attach 2–3 practical self-check questions per case.
5. Format as a monthly memo with a reviewer sign-off block for the compliance file.

Output format:
- Monthly Enforcement Briefing Header (Period, Firm Profile Scope, Reviewer Sign-Off Block)
- Top Monthly Themes (3–5 bullets)
- Case Breakdown Table & Detailed Summaries (with Release Number, Date, Rules Cited, Facts, Sanctions, Practical Takeaways)
- Suggested Follow-Up Questions for Compliance

Rules:
- Cite exact SEC release numbers, FINRA case numbers, dates, and URLs for every action.
- Separate factual findings in the regulatory order from internal firm commentary.
- Present for compliance officer review before internal circulation or filing.
```

## FAQ

### Why keep monthly enforcement summaries in the compliance file?

Maintaining dated regulatory awareness memos shows examiners that the CCO actively monitors industry enforcement trends and evaluates their relevance to the firm’s controls.

### How does this differ from the Enforcement self-check agent?

This agent summarizes what regulators penalized across the industry each month; the Enforcement self-check agent then takes those relevant actions and tests your own firm’s records against the same patterns.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
