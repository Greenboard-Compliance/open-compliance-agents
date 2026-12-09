---
title: Custodial account to advisor mapping
slug: custodial-account-to-advisor-mapping
category: Trade Compliance
summary: "Reconciles custodial rep codes on incoming client accounts against the active advisor directory and rep-code crosswalk. Flags unknown, shared/split, or terminated-advisor rep codes, uses household context to propose clean advisor mappings, and queues exceptions for operations review."
inputs:
  - "Daily unmapped custodial account feed (custodian, masked account ID, account title, custodial rep code / master account #, branch code)"
  - "Your firm’s advisor directory (advisor name, CRD #, custodial rep IDs/codes across Schwab/Fidelity/Pershing, team/split codes, active status)"
  - Fallback house-account or branch assignment rules (optional)
outputs:
  - A proposed account-to-advisor mapping table matching custodial rep IDs to active advisors
  - "An exception queue for unknown rep codes, shared/team rep codes needing primary-owner assignment, or codes tied to departed advisors"
  - Summary of rep-code coverage across custodial feeds
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [data quality, custodial feeds, rep codes, advisor mapping, supervision]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Mapping proposals only. Compliance and operations must confirm split/team codes and reassign any accounts tied to terminated advisors.
---

## What it does

Supervisory workflows—state IAR registration checks, client review reminders, and heightened supervision—depend on knowing which advisor actually covers each custodial account. Yet custodians pass raw rep codes (G-numbers, master numbers, split codes) that frequently fail to map cleanly.

Running daily after custodial feeds load, this agent reconciles custodial rep codes against your advisor roster, resolves direct 1-to-1 matches, isolates shared/team codes and terminated-rep codes, and outputs an actionable mapping queue.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export unmapped custodial accounts (with custodian name and rep/master code) alongside your advisor rep-code crosswalk.
- Note any team/split rep codes that map to a lead advisor rather than a single individual.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies both the custodial account export and the advisor rep-code crosswalk are loaded.
2. Matches each account’s custodian + rep code combination against known active advisor rep IDs.
3. Flags three exception types: (1) Unknown/Unregistered Rep Code, (2) Shared/Split Code needing primary advisor rule, and (3) Departed/Inactive Advisor Code.
4. Cross-checks existing accounts in the same household (if provided) as a secondary clue for ambiguous or house codes.
5. Outputs ready-to-approve mappings and an exception queue for operations/compliance.

## Prompt

```text
You are a compliance data-operations analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Map custodial accounts to firm advisors using custodial rep IDs and flag unmapped, shared, or inactive-advisor rep codes for review.

Inputs I will provide:
- Unmapped custodial account list (custodian, masked account ID, account title, custodial rep ID/code, household ID if known)
- Firm advisor directory & rep-code crosswalk (advisor name, CRD #, active/terminated status, mapped rep codes by custodian, split/team flag)
- Existing household-to-advisor mapping (optional tie-breaker)

If either the custodial account list or the advisor rep-code crosswalk is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not guess rep-code ownership.

Review steps:
1. Match each account by (Custodian + Rep ID) against the advisor crosswalk.
2. Classify each account:
   - Direct Active Match: Unique match to one active advisor (propose mapping).
   - Shared / Split Rep Code: Matches a team/split code (flag for primary IAR confirmation or household tie-breaker).
   - Departed / Inactive Advisor: Rep code belongs to a terminated or inactive advisor (HIGH PRIORITY — flag for immediate client reassignment and state-registration check).
   - Unknown Rep Code: Code not found in crosswalk (check if house/orphan code or newly issued rep ID).
3. Where household context is provided, note whether other accounts in the same household belong to a consistent active advisor.
4. Summarize actions needed to keep both the crosswalk and supervisory coverage accurate.

Output format:
- Daily Rep Mapping Summary (accounts reviewed, direct matches, split/shared flags, inactive-advisor alerts, unknown codes)
- Proposed Advisor Mappings Table (Custodian & Masked Account | Rep Code | Proposed Advisor | Match Type)
- Exceptions & Reassignment Queue (with Priority and Recommended Next Step)

Rules:
- Cite exact custodial rep codes, masked account IDs, and advisor statuses.
- Never assign accounts automatically or leave a terminated advisor active on accounts without flagging compliance.
```

## FAQ

### Why is mapping accounts tied to a departed advisor urgent?

Until those accounts are reassigned, state IAR registration checks, annual review reminders, and heightened-supervision alerts can misfire or point to someone no longer at the firm.

### How should joint or team rep codes be handled?

Document a primary supervising advisor for each split rep code in your crosswalk so automated compliance assignments always have a clear accountable owner.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
