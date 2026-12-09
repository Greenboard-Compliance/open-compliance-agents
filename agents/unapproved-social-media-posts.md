---
title: Unapproved social media posts
slug: unapproved-social-media-posts
category: Marketing Review
summary: "Compares archived social posts from linked employee and firm accounts over the past 7 days against approved marketing submissions. Separates personal posts from business advertisements, flags unapproved posts with performance, testimonial, or promissory risk under SEC Rule 206(4)-1, and prepares a remediation queue."
inputs:
  - "Recent posts from monitored social media accounts (LinkedIn, X, Facebook, Instagram, YouTube, TikTok) with URLs, timestamps, and text/media"
  - Approved marketing review submissions and pre-approved content library items
  - Your firm’s social media policy (what requires pre-approval vs. permitted static/non-business posts)
outputs:
  - A daily exception list of social posts published without a matching approval record
  - "Risk classification for each unapproved post (e.g., investment advice, performance claim, testimonial, repost/like, benign non-business)"
  - Pre-filled review and remediation tickets (takedown vs. retroactive review) for compliance approval
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [social media, marketing review, SEC Rule 206(4)-1, FINRA 2210, supervision]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Detection and triage only. A principal or compliance officer must decide whether an unapproved post requires deletion, edit, or retroactive approval."
---

## What it does

Advisors and reps frequently post market commentary, webinar promos, client wins, or article shares on LinkedIn and X without routing them through pre-approval.

Every business day, this agent reconciles newly captured social media posts from linked accounts against your approved marketing queue and pre-approved content library, applies your social media policy exemptions, and routes unapproved business posts straight into a prioritized review queue.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide the daily capture of published social posts and your list of approved marketing items or templates.
- Specify policy rules—for instance, whether verbatim reposts of firm-approved corporate posts are pre-approved or still require review.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies both social post captures and approved marketing records are available.
2. Matches each published post against approved text, links, and pre-approved template libraries (accounting for minor formatting differences).
3. Applies policy rules to separate benign personal posts from business communications and advertisements.
4. Screens unmatched business posts for high-risk triggers: performance claims, promissory statements, endorsements/testimonials, specific security recommendations, or missing disclosures.
5. Generates a prioritized remediation queue and draft review ticket for each exception.

## Prompt

```text
You are a marketing and communications compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Reconcile newly published posts across monitored employee and corporate social media accounts against approved marketing submissions to surface unapproved business posts.

Inputs I will provide:
- Captured social media posts (account owner, platform, post URL, timestamp, post text, attached media/links, repost flag)
- Approved marketing review submissions and pre-approved social content library
- Firm social media policy (pre-approval scope, static vs. interactive rules, repost rules)

If social post captures or approved marketing records are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess.

Review steps:
1. Compare each captured post against the approved marketing submissions and pre-approved library, flagging exact matches and minor formatting-only variations as Approved.
2. For unmatched posts, assess whether the content falls under firm business communications / Rule 206(4)-1 advertising / FINRA 2210 retail communications or is purely personal/non-business per firm policy.
3. Score every unmatched business post by severity: High (performance claims, specific securities, guarantees, testimonials/endorsements, unapproved product pitches), Medium (market commentary, event promos, third-party article commentary), or Low (benign corporate reshare or administrative update).
4. Draft a remediation recommendation for each exception (immediate takedown/edit request vs. retroactive supervisory review) and check whether the post was properly archived.

Output format:
- Daily summary: posts scanned, matched to approval, personal/out-of-scope, unapproved business exceptions by severity
- Exception table: Date/Time | Author | Platform | Post URL | Excerpt | Severity | Policy/Rule Trigger | Recommended Action
- Draft review & employee follow-up notices for High/Medium exceptions

Rules:
- Cite the exact post URL, timestamp, and quoted text for every flagged item.
- Separate factual text matching from regulatory classification.
- Never message employees or delete posts directly; flag every action for a supervising principal or compliance officer.
```

## FAQ

### Do third-party likes, comments, or reposts trigger Marketing Rule or FINRA 2210 issues?

Yes—if a firm or rep adopts or entangles itself with third-party content (such as endorsing a flattering client comment or commenting on a performance claim), regulators may treat it as firm marketing.

### How do we avoid flooding reviewers with personal posts?

Include clear policy definitions in your input (e.g., non-financial charity events or personal milestones) so the agent classifies them separately from business communications.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
