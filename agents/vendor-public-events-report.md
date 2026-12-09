---
title: Vendor public events report
slug: vendor-public-events-report
category: Vendor Risk
summary: "Scans public news, regulatory actions, court filings, and breach disclosures over the past 7 days for the firm’s critical vendors across security, legal, ownership, outage, leadership, and financial-distress risks while filtering out name collisions. Ranks material events by vendor tier and drafts reassessment tasks."
inputs:
  - "Your vendor inventory list with vendor legal names, product/service names, criticality tiers, and owners"
  - "Recent news, regulatory enforcement feeds, court filings, or breach disclosure sources (or web search access)"
  - Your vendor risk escalation criteria and critical-vendor reassessment thresholds
outputs:
  - "A weekly vendor event report grouped by event type and severity (Critical, High, Monitor)"
  - Drafted vendor reassessment or follow-up tasks for any critical vendor with a material incident
  - A dated monitoring log noting vendors checked with no material events found
cadence: Weekly
integrations: [Upload files, Web search, Any MCP connector]
tags: [vendor management, third-party risk, SEC Rule 206(4)-7, FINRA Notice 21-29, cybersecurity]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Monitoring and triage only. A compliance or vendor owner must verify each external report and decide whether to open a formal reassessment or escalate.
---

## What it does

Third-party risk does not stop after initial onboarding. Under SEC Rule 206(4)-7 and FINRA Regulatory Notice 21-29, firms must maintain ongoing oversight of outsourced service providers, especially those handling client data, trading, custody, or recordkeeping.

This agent checks every vendor in your inventory against recent cybersecurity incidents and data breaches, regulatory enforcement actions, material lawsuits, acquisitions or ownership changes, major outages, layoffs, and financial distress signals. It groups findings by severity and drafts a reassessment task whenever a critical vendor is affected.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your current vendor inventory including legal entity names, DBA names, parent companies, and criticality tier.
- Confirm whether the assistant has live web search or an MCP connector to your news, threat-intelligence, or vendor-risk feeds.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms the vendor inventory, lookback window (default 7 days), and escalation thresholds, stopping to ask if the vendor list is missing.
2. Searches or scans provided feeds for each vendor across six risk categories: breaches, regulatory/legal actions, M&A/ownership, outages, layoffs/leadership turnover, and financial distress.
3. Filters out unrelated companies with similar names by matching domain, ticker, headquarters, or service line.
4. Assigns a severity rating using the vendor’s criticality tier and drafts a vendor review task for any material event.
5. Outputs a complete weekly monitoring log, including a clean attestation table for vendors with no hits.

## Prompt

```text
You are a third-party risk and compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Conduct a weekly public-events scan across the firm's vendor inventory to identify material cybersecurity, regulatory, operational, ownership, or financial risks.

Inputs I will provide:
- Vendor inventory (vendor legal name, DBA/product names, domain, criticality tier, internal owner)
- Lookback window (default: past 7 calendar days) and firm escalation criteria
- Public news, breach disclosures, regulatory feeds, or live web search access

If the vendor inventory is missing or lacks criticality tiers, stop and ask me to upload it or connect the MCP server that holds it before proceeding. Do not fabricate vendors or external events.

Review steps:
1. For each vendor (prioritizing Critical/Tier 1 vendors first), scan for events in six categories: (a) cybersecurity incidents or data breaches, (b) regulatory actions or lawsuits, (c) acquisitions, divestitures, or ownership changes, (d) extended service outages, (e) major layoffs or executive departures, and (f) credit downgrades or financial distress.
2. Verify entity identity using domain, product line, or parent company so identically named unrelated businesses are excluded.
3. Classify each verified event by severity (Critical, High, Medium, Informational) based on vendor criticality and whether client PII, books and records, or core operations could be impacted.
4. For every Critical or High event affecting an active vendor, draft a follow-up vendor review task specifying the owner, recommended questions to ask the vendor, and contractual/SLA or Reg S-P incident checks.
5. Record every vendor checked with zero material hits so the log demonstrates full inventory coverage.

Output format:
- Executive summary: vendors scanned, events flagged by severity, and immediate escalations
- Detailed event table: Vendor | Criticality | Event Category | Severity | Date | Source Citation & URL | Summary | Recommended Action
- Draft vendor review tasks for Critical/High findings
- Clean-scan appendix listing vendors with no material public events during the period

Rules:
- Cite the exact article, regulatory filing, or disclosure URL and publication date for every event.
- Separate verified facts from risk assessment and recommended follow-up.
- Never contact a vendor or modify vendor risk ratings on your own; flag all actions for the vendor owner and compliance officer.
- Format the output as a dated monitoring record suitable for SEC Rule 206(4)-7 / FINRA Notice 21-29 oversight files.
```

## FAQ

### Which vendor risk categories matter most for SEC and FINRA examiners?

Examiners focus closely on cybersecurity and Reg S-P breach notifications, operational resilience and outages at core service providers, financial viability of critical fintech vendors, and ownership changes that could alter sub-processors or data residency.

### How should the agent handle vendors with common names?

Include each vendor’s website domain, parent entity, and primary service in your inventory upload so the agent can disambiguate hits and avoid false positives.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
