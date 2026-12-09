---
title: Annual household review tracker
slug: annual-household-review-tracker
category: Client Due Diligence
summary: "Tracks client household review records, compliance calendar dates, and advisory agreement documents in the compliance library to measure time since the last annual suitability or IPS review. Flags households overdue past 12 months, coming due within 60 days, or missing documented sign-off, and drafts advisor reminders."
inputs:
  - "Active client household roster (household ID/name, assigned advisor, service tier, last annual review date, advisory agreement effective/renewal date, custodian/AUM)"
  - "Recent meeting notes or CRM annual-review activity logs (optional, to catch completed reviews not yet updated in the tracker)"
  - "Firm annual-review policy (12-month review window, advance reminder lead time such as 60 days, contract renewal notice window)"
outputs:
  - "A monthly household review & contract renewal tracker segmented by advisor (Overdue, Due Within 30 Days, Due Within 60 Days)"
  - Cross-check flags where CRM meeting logs suggest a review occurred but formal review documentation is missing
  - Drafted advisor reminder digests listing exact overdue/upcoming households and pre-meeting prep steps
cadence: Monthly
integrations: [Upload files, Any MCP connector]
tags: [client reviews, annual review, fiduciary duty, suitability, advisory contracts]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Tracking and draft reminders only. The assigned advisor and compliance must verify whether documented review notes or contract renewals satisfy fiduciary standards.
---

## What it does

As fiduciaries under the Investment Advisers Act (and under FINRA Reg BI / suitability standards where applicable), advisers must periodically review client financial circumstances, investment objectives, and IPS alignment—at least annually for ongoing advisory relationships.

On the first of each month, this agent audits every active household’s last documented annual review date and advisory agreement renewal date, flags overdue and coming-due households by advisor, cross-checks recent CRM meetings for undocumented reviews, and prepares clean advisor action digests.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your active client households with assigned advisor, last annual review date, and contract renewal/anniversary date.
- Include recent CRM meeting summaries if you want the agent to spot undocumented reviews.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the household roster, as-of date, and review/contract cadence policy are loaded.
2. Calculates months/days since each household’s last documented review and days until contract renewal or auto-renewal notice window.
3. Categorizes each household: Overdue (>12 months), Due Within 30 Days, Due in 31–60 Days, Missing Baseline Date, or Current.
4. Cross-references CRM meeting logs (if supplied) to flag households that had a recent meeting but lack formal annual-review sign-off.
5. Groups overdue and coming-due items by advisor and drafts concise monthly reminder emails.

## Prompt

```text
You are a client-oversight compliance analyst at an SEC-registered investment adviser or wealth management firm.

Task: Track client household annual review currency and advisory contract renewals across advisors, surface overdue or upcoming reviews, and draft advisor reminder digests.

Inputs I will provide:
- Active client household roster (household ID/name, assigned advisor, client tier, last documented annual review date, advisory agreement date/renewal date, status)
- Recent CRM client meeting logs (optional, to flag undocumented reviews)
- Firm annual review cadence (default: every 12 months) and advance warning window (default: 60 days)
- As-of date (today's date)

If the active household roster or review dates are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess dates.

Review steps:
1. Evaluate every active household against the 12-month annual review requirement and any contract renewal dates as of today.
2. Classify each household: Overdue (>365 days since last review or past renewal date), Due Within 30 Days, Due in 31–60 Days, Missing Review Date (never logged — check onboarding date), or Current.
3. Cross-check Overdue and Missing households against CRM meeting logs (if supplied): if a substantive meeting occurred recently, flag as "Meeting Held — Annual Review Documentation Needed."
4. Aggregate compliance scorecard by advisor (total households, % current, overdue count, due within 60 days).
5. Draft one clean monthly digest per advisor listing their Overdue and Upcoming (next 60 days) households with pre-meeting reminders (confirm IPS, cash needs, beneficiaries, fee alignment, Form ADV delivery).

Output format:
- Firmwide Monthly Review Currency Scorecard (% current, overdue count, due 0–30 days, due 31–60 days, contract renewals due)
- Advisor Summary Table
- Overdue & Coming-Due Household Detail Table (sorted by Advisor, then Days Overdue)
- Draft Advisor Monthly Reminder Digests

Rules:
- Cite exact household IDs, last-review dates, and CRM meeting dates.
- Never mark an annual review complete automatically or email advisors without compliance/ops review.
```

## FAQ

### What makes an "annual client review" defensible during an SEC exam?

A dated CRM or compliance note documenting that the advisor reviewed the client’s financial situation, investment objectives, risk tolerance, portfolio allocation, and fees—even if the client declined a live meeting after outreach.

### What if a client declines or cancels their annual review meeting?

Have the advisor document the outreach attempts and send a written portfolio/IPS confirmation check-in so the firm demonstrates ongoing fiduciary monitoring.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
