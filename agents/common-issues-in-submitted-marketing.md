---
title: Common issues in submitted marketing
slug: common-issues-in-submitted-marketing
category: Marketing Review
summary: "Analyzes marketing review submissions and reviewer feedback from the past 30 days to classify recurring compliance issues such as substantiation, promissory claims, performance disclosures, and ratings. Flags top rejection themes by content type and submitter group, and drafts field training points with compliant examples."
inputs:
  - "Past 7–30 days of marketing review submissions, reviewer comments, rejections, and required edits"
  - "Submitter metadata (author, team, branch, or content type such as deck, social, email, blog)"
  - "Your firm’s marketing compliance guidelines (optional, for linking guidance)"
outputs:
  - A ranked weekly digest of the most common marketing compliance issues and rule categories
  - "Breakdown of repeat issue patterns by team, content type, or submitter"
  - "Short, plain-language training points and pre-submission checklist reminders"
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [marketing review, SEC Rule 206(4)-1, FINRA 2210, compliance training, adviser marketing]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Analytics and training drafts only. Compliance leadership must review training points and any coaching outreach before distributing to reps.
---

## What it does

Compliance reviewers often flag the same avoidable mistakes week after week—missing net-of-fee figures, unsubstantiated superlatives, missing testimonial disclosures, or stale date references.

This agent aggregates the past week’s marketing review comments and revisions, clusters recurring error themes, highlights which teams or content types generate the most rework, and drafts concise coaching bullets you can drop straight into a sales huddle or newsletter.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the past week’s marketing submissions along with reviewer notes, revision requests, and dispositions.
- Decide whether you want results segmented by rep, region, or content format (pitch decks, social posts, emails).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Validates the marketing submission log and reviewer feedback data, asking for missing fields if needed.
2. Normalizes reviewer comments into standardized compliance themes (e.g., substantiation, promissory wording, net/gross performance, disclosures, third-party ratings).
3. Calculates issue frequency, first-pass rejection rate, and repeat patterns by content type and submitter group.
4. Pulls anonymized or cited examples of common pitfalls and pairs each with the compliant alternative.
5. Drafts a crisp weekly digest and 3–5 practical pre-submission reminders for the field.

## Prompt

```text
You are a marketing compliance analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Analyze the past week's marketing review submissions and reviewer comments to identify recurring compliance mistakes and draft practical training points for submitters.

Inputs I will provide:
- Weekly marketing review submissions (submission ID, title, content type, submitter/team, disposition, reviewer comments)
- Firm marketing guidelines or checklist (optional)

If the marketing submission records or reviewer comments are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not fabricate metrics or examples.

Review steps:
1. Parse every submission from the period and extract all reviewer objections, required edits, and rejection reasons.
2. Group issues into clear compliance categories (e.g., unsubstantiated claims, promissory/guaranteed language, performance presentation & net-of-fees, testimonial/endorsement disclosures, third-party rating criteria, missing firm disclosures, outdated stats).
3. Rank categories by frequency and highlight repeat patterns by content type or team (avoid naming individuals punitively unless requested—group constructively).
4. Select 2–3 concrete before/after examples from the week's reviews showing how a flagged phrase was fixed.
5. Draft short, actionable pre-submission training points tailored to the top three issues.

Output format:
- Weekly metrics snapshot: total reviewed, approved first pass vs. revisions required, top 5 issue categories
- Issue breakdown table: Issue Category | Count | % of Revisions | Common Content Types | Example Reviewer Note (with Submission ID)
- Draft field training points ("What got flagged this week & how to pass first review")

Rules:
- Cite the exact submission IDs behind every metric and example.
- Separate empirical submission counts from training recommendations.
- Keep all coaching drafts for compliance approval before distribution.
```

## FAQ

### How does tracking first-pass approval rates help a compliance program?

Rising first-pass approval rates after targeted rep coaching provide concrete evidence during SEC or FINRA exams that your supervisory controls and training actually work.

### Can this run monthly or quarterly instead of weekly?

Yes—simply adjust the date range of exported submissions to run the same trend analysis monthly or for quarterly compliance committee reporting.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
