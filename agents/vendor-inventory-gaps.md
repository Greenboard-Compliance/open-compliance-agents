---
title: Vendor inventory gaps
slug: vendor-inventory-gaps
category: Vendor Risk
summary: "Cross-checks contracts, policies, and annual review documents in the compliance library against the official vendor inventory, normalizing corporate aliases and product names. Flags unregistered active third parties with inferred service and data-access details and drafts vendor onboarding records for review."
inputs:
  - Your current vendor management inventory export
  - "Firm policies, procedures, and annual review documents referencing third-party tools or service providers"
  - "Vendor contracts, DPAs, or accounts payable / SaaS spend exports for the period"
outputs:
  - "A list of vendors referenced in contracts, spend, or policies that are missing from the vendor inventory"
  - "Drafted vendor inventory records (name, inferred service category, data access indicators, source citation) for each gap"
  - A reconciliation summary of matched vs. unrecorded vendors
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [vendor management, third-party oversight, SOC 2, annual review, shadow IT]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Drafts only. A compliance or procurement owner must confirm whether each unrecorded vendor is active and approve adding it to the official inventory.
---

## What it does

A vendor diligence program is only as reliable as its inventory. Firms routinely sign new SaaS agreements, reference sub-advisers or archiving tools in policies, or pay software invoices that never get logged in the formal vendor register.

Every quarter, this agent reads your policies, executed contracts, annual review memos, and optional SaaS spend logs, normalizes entity names against your vendor register, and drafts pre-populated vendor records for every gap it uncovers.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your active vendor register with legal names, aliases, and statuses.
- Gather the contracts, policies, annual review drafts, or AP vendor lists you want reconciled.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies that both the current vendor register and at least one source corpus (contracts, policies, or spend) are present.
2. Extracts every third-party organization, software platform, custodian, data provider, or consultant named in the source documents.
3. Normalizes corporate aliases and parent/product names against the existing vendor inventory.
4. Flags every active or referenced vendor missing from the register and extracts clues about its service, data access, and business owner.
5. Produces a gap table and drafted onboarding records ready for review.

## Prompt

```text
You are a vendor risk and compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Reconcile the firm's official vendor inventory against policies, contracts, annual compliance reviews, and spend records to identify unrecorded third-party service providers.

Inputs I will provide:
- Current vendor inventory (vendor name, aliases, status, tier, owner)
- Firm policies, written supervisory procedures, and annual review memos
- Executed vendor contracts, order forms, DPAs, or accounts payable vendor lists

If the vendor inventory or source documents are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess.

Review steps:
1. Extract every third-party vendor, SaaS tool, data feed, consultant, sub-adviser, or custodian mentioned across the source documents.
2. Normalize naming variations (e.g., product brand vs. legal entity name) against the official vendor inventory.
3. Exclude internal firm entities, regulators, and clearly inactive historical references (note any uncertain ones separately).
4. For each vendor missing from the inventory, identify: where it appeared, inferred service category, whether it likely accesses client PII or firm books and records, and any internal owner named in the source.
5. Draft a pre-filled vendor inventory entry for each gap, marking fields that require human confirmation.

Output format:
- Reconciliation summary: total entities extracted, matched, excluded, and missing from inventory
- Missing vendor table: Vendor Name | Where Referenced (Document & Section) | Likely Service | Potential PII / Books-and-Records Access | Suggested Risk Tier | Draft Owner
- Pre-filled draft vendor records for each missing vendor

Rules:
- Cite the exact document title, contract filename, or invoice line for every missing vendor.
- Separate facts stated in the source documents from inferred risk tiers or data-access assumptions.
- Do not add records to live systems automatically; present drafts for admin review.
```

## FAQ

### Why include accounts payable or expense exports alongside contracts?

Self-serve SaaS tools and AI subscriptions are often expensed on corporate cards without a formal contract review, making AP exports the fastest way to catch unvetted vendors.

### How should parent companies and product names be handled?

List known product brands alongside parent legal names in your inventory export so the agent can distinguish a covered subsidiary product from an unrecorded vendor.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
