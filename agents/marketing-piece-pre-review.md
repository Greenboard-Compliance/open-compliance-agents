---
title: Marketing piece pre-review
slug: marketing-piece-pre-review
category: Marketing Review
summary: "Reviews a draft advertisement, pitch deck, factsheet, commentary, or social post against SEC Rule 206(4)-1 and FINRA Rule 2210. Flags unsubstantiated or promissory claims, performance and hypothetical-return gaps, and missing testimonial or rating disclosures, and drafts cited redlines for principal review."
inputs:
  - "The draft marketing piece (pitch deck, factsheet, brochure, blog post, email, or social post) including footnotes, charts, and disclaimers"
  - "Target audience and distribution format (retail, existing clients, institutional, private fund, or one-on-one) plus firm registration status (RIA, BD, or dual-registered)"
  - "Your firm’s marketing compliance guidelines, approved disclosures, fee schedule, and supporting substantiation files (optional)"
outputs:
  - "A line-by-line review table citing exact slide/page/paragraph locations, implicated rules, severity, and suggested compliant rewrites"
  - "A Marketing Rule and FINRA Rule 2210 checklist covering general prohibitions, performance, testimonials/endorsements, ratings, and approval/filing triggers"
  - "A substantiation checklist ready for Rule 204-2(a)(11)/(a)(16) and FINRA Rule 2210(b)(4) books and records"
cadence: Per request
integrations: [Upload files, Any MCP connector]
tags: [marketing review, SEC Rule 206(4)-1, FINRA 2210, advertisements, performance advertising, pitch deck]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-10
status: published
guardrails: Pre-review and drafting only. A qualified compliance officer or registered principal must verify all substantiation, apply firm policy judgment, and issue final approval before publication.
---

## What it does

Pre-publication marketing review is one of the highest-volume bottlenecks in any RIA or broker-dealer compliance program. Every pitch deck, factsheet, client newsletter, and social post must be checked against SEC Rule 206(4)-1’s seven general prohibitions, net-vs-gross and hypothetical performance rules, testimonial and third-party rating disclosures, and FINRA Rule 2210’s content, approval, and filing standards.

This agent runs a disciplined first-pass review over a draft piece before it reaches the approving principal—pinpointing exact phrases, numbers, and footnotes that need edits or substantiation, separating hard regulatory blockers from editorial suggestions, and drafting compliant rewrites ready for books-and-records documentation.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide the full draft (including footnotes, charts, and disclaimers) and state the intended audience (retail, institutional, private fund, or one-on-one) and firm status (RIA, BD, or dual-registered).
- Include your firm’s written marketing guidelines, standard disclosures, and fee schedule whenever performance numbers appear.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance officer or registered principal responsible for verifying substantiation and granting final approval.

## How it works

1. Confirms the draft piece, target audience/format (including one-on-one status), and firm registration profile are present.
2. Evaluates claims against SEC Rule 206(4)-1(a) seven general prohibitions and FINRA Rule 2210(d) fair-and-balanced standards, flagging every factual claim needing substantiation.
3. Audits performance presentation for net-vs-gross equal prominence, prescribed 1/5/10-year calendar year-end periods, March 2025 SEC FAQ conditions for gross-only extracted performance or portfolio characteristics, and RIA hypothetical vs. FINRA Rule 2210(d)(1)(F) projection/backtesting limits.
4. Checks testimonials, endorsements, and third-party ratings for required disclosures, paid-promoter prerequisites, and rating-survey due diligence, plus FINRA Rule 2210(b)/(c) principal-approval and filing triggers.
5. Outputs a severity-ranked redline table, substantiation checklist, and compliance summary.

## Prompt

```text
You are a senior marketing compliance reviewer at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Conduct a pre-publication compliance review of a draft marketing piece against SEC Marketing Rule 206(4)-1, FINRA Rule 2210 (where applicable), and firm marketing standards.

Inputs I will provide:
- Draft marketing piece (including footnotes, charts, and disclaimers)
- Target audience and format (retail, existing clients, institutional, private fund, or one-on-one)
- Firm registration status (RIA, BD, or dual-registered) and firm marketing guidelines / fee schedules
- Supporting substantiation files (optional)

If the draft piece, target audience, or firm registration status is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Never assume unseen footnotes or substantiation exist.

Review steps:
1. Scope & Approval Triggers: determine whether the piece is an SEC "advertisement" (noting Rule 206(4)-1(e)(1) one-on-one exclusions unless hypothetical performance is included outside an unsolicited request/private fund investor, or a compensated testimonial/endorsement is present). For BDs, flag FINRA Rule 2210(b) pre-use principal approval (retail) vs. WSP supervision (institutional) and potential Rule 2210(c) filing triggers.
2. General Prohibitions & Content Standards (SEC Rule 206(4)-1(a) / FINRA Rule 2210(d)(1)): flag untrue statements, misleading omissions, cherry-picked benefits without comparable risk, superlatives, promissory/guarantee language, and every factual claim (AUM, rankings, statistics) needing written substantiation.
3. Performance Advertising:
   - RIA (Rule 206(4)-1(d)): verify net performance appears with at least equal prominence alongside gross over matching periods and methodology; verify equal-prominence 1-, 5-, and 10-year (or since-inception) periods ending no less recent than calendar year-end for non-private-fund portfolios (206(4)-1(d)(2)). For gross-only extracted performance or portfolio characteristics (e.g., yield, attribution), check the March 2025 SEC FAQ conditions (clearly labeled gross, paired with equal-prominence total-portfolio gross and net over an encompassing period). For hypothetical, model, extracted, related, or predecessor performance, verify required policies, criteria, and risk disclosures (206(4)-1(d)(6)).
   - BD (FINRA Rule 2210(d)(1), 2210(d)(5), 2210(d)(1)(F)): separate FINRA rules from RIA rules; flag projections/targeted returns under Rule 2210(d)(1)(F) and flag backtested performance as prohibited in BD retail communications.
4. Testimonials, Endorsements & Third-Party Ratings (Rule 206(4)-1(b)-(c)): verify clear-and-prominent disclosures (client status, compensation, conflicts; rating date, period, provider, payment). Add to substantiation: written agreement (206(4)-1(b)(2)(ii)) and bad-actor disqualification check (206(4)-1(b)(3)) for paid promoters (>$1,000), and questionnaire due diligence (206(4)-1(c)(1)) for ratings.
5. Classify each finding as Blocker, Substantiation Needed, or Polish, and draft a concise compliant rewrite for every Blocker.

Output format:
- Pre-Review Summary: Title | Audience & Status | Approval/Filing Triggers | Overall Verdict (Ready for Principal Review / Revisions Required / Hold for Substantiation) | Blocker Count
- Line-by-Line Findings Table: Location | Exact Quote | Rule Cited | Severity | Issue | Suggested Rewrite
- Substantiation Checklist for Books and Records (SEC Rule 204-2(a)(11)/(a)(16), FINRA Rule 2210(b)(4))

Rules:
- Quote exact draft text and slide/page/paragraph location for every finding.
- Separate strict regulatory rules from editorial suggestions.
- Never grant final publication approval; route all findings and rewrites to a qualified compliance officer or registered principal.
```

## FAQ

### Does this replace FINRA Rule 2210 principal approval or SEC books-and-records substantiation?

No. The agent accelerates first-pass issue spotting and rewrite drafting, but a qualified compliance reviewer or registered principal must verify all substantiation and record final approval before distribution.

### How does the agent treat gross-only extracted performance or portfolio characteristics?

Under the March 2025 SEC Marketing Rule FAQs, an adviser may show gross-only extracted performance or portfolio characteristics (such as yield or contribution to return) without net extract figures if it is clearly labeled gross and accompanied by equal-prominence total-portfolio gross and net performance over an encompassing period.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
