---
title: Comms archive coverage gap check
slug: comms-archive-coverage-gap-check
category: Recordkeeping
summary: "Reconciles the active employee roster and approved communications channel inventory against archiving connector health logs and captured message counts across email, text, chat, and social feeds. Flags unmonitored active staff, silent or stalled feeds, sharp volume drops, and unlinked aliases, and drafts IT escalation tickets."
inputs:
  - Active employee / registered-rep roster (name or employee ID, email addresses/aliases, department/role, hire date, approved messaging/social handles, leave or termination status)
  - Archiving coverage and connector health report (monitored user list, channel/connector status, last sync timestamp, daily/weekly captured message counts, 30-day baseline volume, error logs)
  - Approved electronic communications channel policy (email, SMS/text, Teams/Slack, LinkedIn/social, CRM/WhatsApp business)
outputs:
  - Weekly Archive Coverage Health Scorecard (active staff coverage %, healthy vs. degraded connectors, silent accounts, volume-drop anomalies)
  - Coverage & Ingestion Gap Table (unarchived active employees, stalled/errored connectors, >70% volume drops, unlinked aliases, and orphaned terminated accounts)
  - Prioritized IT & Archiving Vendor Escalation Tickets plus CCO recordkeeping-gap documentation memo
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [communications archiving, archive gaps, SEC Rule 204-2, Rule 17a-4, FINRA 4511, books and records, connector health]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-11
status: published
guardrails: "Coverage monitoring and triage only. Compliance and IT must confirm whether a zero-volume account reflects leave, a non-client role, or a broken connector, and verify backfill completeness before closing any gap."
---

## What it does

Communications archiving gaps rarely announce themselves loudly: a new hire’s mailbox isn’t added to the journaling group, an OAuth token expires on a rep’s LinkedIn or SMS connector, or a renamed email alias stops flowing into the archive. Months later—often during an SEC or FINRA exam production—the firm discovers missing books and records under SEC Rule 204-2(a)(7), Exchange Act Rule 17a-4(b)(4), or FINRA Rule 4511.

This agent reconciles your active employee directory and approved communications channels against archiving ingestion reports and connector health logs. It catches active users missing from archiving, connectors with sync errors or >48-hour stalls, sharp >70% message-volume drops against 30-day baselines, and unmapped email aliases or handles, then drafts prioritized IT and vendor remediation tickets.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your active employee and registered-representative roster with primary email, secondary aliases/shared mailboxes, approved mobile/SMS numbers or social handles, hire dates, and leave/termination statuses.
- Export your archiving platform’s user coverage report, connector sync statuses, and trailing 7-day vs. 30-day captured message counts per user and per channel.
- Include your approved electronic communications policy so only in-scope channels and roles are expected to archive.
- Remove or mask employee personal phone numbers or unrelated HR fields not needed to reconcile archiving coverage.
- Designate the compliance operations lead and IT administrator responsible for verifying connector errors and coordinating historical backfill.

## How it works

1. Confirms both the active employee roster and archiving coverage/health report are loaded, requesting missing channel or baseline columns before scoring.
2. Reconciles active employees (especially recent hires within the past 30 days) and shared business mailboxes against the archived user list to find unmonitored accounts or unlinked aliases.
3. Checks connector health logs for explicit errors, expired credentials/tokens, or last-sync timestamps older than 48 hours across email, chat, SMS/text, and social feeds.
4. Screens active monitored users and firm-wide channels for silent drops—zero captured messages over 7+ business days (excluding documented leave) or a >70% drop against the prior 30-day weekly average.
5. Flags deactivated or terminated employees still consuming active capture licenses (while confirming retention holds remain intact) and drafts IT/vendor remediation tickets and a gap-tracking log for CCO sign-off.

## Prompt

```text
You are a recordkeeping and archiving operations analyst supporting a Chief Compliance Officer at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Reconcile the active employee roster and approved communications channels against archiving connector health logs and message-volume reports to detect missing users, broken or stalled feeds, and silent capture drops.

Inputs I will provide:
- Active employee / rep directory (employee ID/name, role, hire date, status/leave flag, primary email, aliases/shared mailboxes, approved SMS/chat/social handles)
- Archiving coverage & ingestion report (monitored user/handle, channel/connector, connector status, last sync timestamp, error message, captured message count for last 7 days and trailing 30-day weekly average)
- Approved communications channel policy (optional)

If either the active employee directory or the archiving coverage/health report is missing, stop and ask me to upload them or connect the MCP server that holds them before running the check. Never fabricate sync timestamps, message counts, or user mappings.

Audit steps:
1. Roster-to-Archive Reconciliation: Compare every active in-scope employee, recent hire, and listed business alias/shared mailbox against the monitored archive list across each approved channel. Flag any active user or approved handle missing from archiving as Critical.
2. Connector & Sync Health Check: Flag any channel connector showing Failed, Disconnected, Token Expired, Auth Error, or a last successful sync older than 48 hours. Group affected users by connector/vendor so IT can resolve systemic outages first.
3. Silent Drop & Zero-Volume Detection: Flag (a) any firm-wide channel whose 7-day captured volume dropped >50% vs. its 30-day weekly average, and (b) any individual active user (not on documented leave) with 0 captured messages over 7 days or a >70% drop vs. their 30-day baseline.
4. Alias, Domain & Offboarding Hygiene: Flag mismatched email domains/aliases between HR and the archive, duplicate user entries, and terminated employees still showing active capture errors (noting that historical archives must remain retained for the full SEC Rule 204-2 / Rule 17a-4 / FINRA Rule 4511 retention period even after disabling live capture).
5. Backfill & Incident Assessment: For every confirmed gap with a known outage window, state the exact affected date range and whether historical backfill from the source platform (e.g., Microsoft 365, Google Workspace, Slack, SMS carrier) should be requested, plus whether a recordkeeping incident note should be opened for the CCO.

Output format:
- Weekly Archive Coverage Scorecard: Active In-Scope Staff | Fully Covered % | Missing Staff/Handles | Errored/Stalled Connectors | Silent Volume-Drop Alerts | Offboarded Accounts Needing Cleanup
- Critical & High Coverage Gaps Table: Severity | Gap Type (Unmonitored User / Errored Connector / Stalled Sync / Silent Drop / Unlinked Alias) | User or Channel | Last Sync / Volume vs. Baseline | Estimated Gap Window | Recommended Action (Connect / Re-Auth / Backfill / Verify Leave)
- Draft IT & Archiving Vendor Escalation Tickets (grouped by connector/root cause)
- Draft CCO Recordkeeping Gap Note (for any multi-day outage requiring backfill verification)

Rules:
- Cite exact user IDs/handles, channel names, sync timestamps, and volume figures from the provided reports, alongside SEC Rule 204-2(a)(7), Exchange Act Rule 17a-4(b)(4), and FINRA Rules 4511 & 3110.
- Never assume zero volume equals a broken feed without checking leave/role notes—mark unconfirmed zero-volume users for IT/HR verification.
- Never recommend deleting historical archive records for departed staff; separate disabling live ingestion from preserving WORM/retention archives.
```

## FAQ

### How is this different from the Archive flag trends report or Website archive failure alerts?

`website-archive-failure-alerts` monitors scheduled web crawlers, and `archive-flag-trends-report` analyzes quarterly surveillance alert volumes and reviewer clearance rates. This agent audits weekly **ingestion completeness**—making sure every active employee, alias, and approved comms connector (email, chat, SMS, social) is actually flowing into the archive before months of records go missing.

### What should compliance do once an archiving outage is fixed?

Verify whether the source platform (such as Microsoft 365, Google Workspace, Slack, or your SMS carrier) retains the missed messages, run a targeted historical backfill into the archive, verify message counts match, and document the outage window and remediation steps in your books-and-records incident log.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
