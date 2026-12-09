---
title: Unapproved event promotion
slug: unapproved-event-promotion
category: Marketing Review
summary: "Scans archived outbound emails and social posts from the past 14 days for promoted webinars, seminars, workshops, and client events and cross-checks each against approved marketing submissions by title, URL, or date. Flags unapproved promotions or co-sponsored events and drafts review records noting missing disclosures."
inputs:
  - Past week’s archived outbound emails and social media posts
  - Approved marketing submissions and event-approval records
  - Your firm’s event and seminar compliance policy (including co-sponsored/third-party speaker rules)
outputs:
  - "A list of promoted webinars, seminars, client appreciation dinners, and conferences lacking an approved marketing ticket"
  - "Event details extracted per hit (event title, date, host/co-sponsor, registration URL, speaker claims)"
  - Draft marketing review submissions and rep follow-up notes for compliance approval
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [events, webinars, marketing review, FINRA 2210, SEC Rule 206(4)-1]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Detection and triage only. A compliance reviewer must verify whether an event promo was exempt, previously approved under another title, or requires immediate review."
---

## What it does

Advisors frequently send out webinar invites, educational workshop flyers, or client dinner emails directly from CRM or LinkedIn without realizing seminar scripts, slide decks, and third-party co-host disclosures require pre-approval.

This weekly agent scans outbound emails and social posts for event-promotion signals (registration links, RSVP language, seminar dates, speaker bios), matches them against approved marketing requests, and flags unapproved event promotions with extracted details ready for review.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export archived outbound emails and social posts for the past 7 days plus your approved marketing review log.
- Clarify any policy exemptions (e.g., 1-on-1 client calendar invites vs. multi-recipient seminar invitations).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies archived communications and marketing approval records are loaded.
2. Scans emails and posts for event keywords (webinar, seminar, workshop, RSVP, register, Eventbrite, Zoom webinar, keynote, panel) and multi-recipient invites.
3. Extracts the event name, date, registration URL, co-sponsors (e.g., wholesalers or product sponsors), and promotional claims.
4. Cross-checks each event against approved marketing submissions by event title, URL, or date.
5. Flags unmatched events and drafts review records noting any missing disclosures, deck approvals, or non-cash compensation checks.

## Prompt

```text
You are a marketing compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Scan recent outbound emails and social media posts to detect promoted events, webinars, or seminars that lack a matching approved marketing submission.

Inputs I will provide:
- Archived outbound emails and social media posts for the past 7 days
- Approved marketing review submissions and event calendar
- Firm seminar, webinar, and third-party co-sponsorship policy (optional)

If communications data or the approved marketing log is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess.

Review steps:
1. Scan communications for event promotion indicators: registration links (Zoom, Eventbrite, Luma, landing pages), RSVP calls to action, seminar/webinar titles, dates, venues, and speaker announcements. Exclude clear 1-on-1 scheduling emails.
2. For each detected event promotion, extract: event title, date/time, sender/author, channel, registration link, co-hosts/sponsors, and any promotional claims (e.g., tax/retirement promises, free meal/gift offers).
3. Match each event against the approved marketing review log using title, registration URL, date, or submitter.
4. For unmatched promotions, assess key risks: unapproved invite copy, missing seminar slide deck review, undisclosed product sponsor / FINRA Rule 2320/3220 non-cash compensation, or promissory seminar claims.
5. Prepare a pre-filled review entry for each unmatched promotion.

Output format:
- Weekly summary: communications scanned, distinct events detected, matched to approvals, unapproved exceptions
- Unapproved event table: Event Title | Date | Sender | Channel | Registration URL | Co-Sponsor | Risk Flags | Source Message Citation
- Draft marketing review packets for unmatched events

Rules:
- Cite the exact message ID, social post URL, timestamp, and quoted excerpt for every finding.
- Separate factual extraction from compliance risk judgment.
- Do not contact employees or cancel events on your own; route all exceptions to compliance.
```

## FAQ

### Why do co-sponsored seminars create extra compliance risk?

When a product wholesaler or fund sponsor pays for or co-hosts an advisor’s seminar, firms must supervise the event materials and track non-cash compensation limits and conflict disclosures.

### What if an event was approved under a slightly different working title?

The agent matches on registration URLs, dates, and speaker names in addition to exact titles, and flags ambiguous near-matches for human confirmation.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
