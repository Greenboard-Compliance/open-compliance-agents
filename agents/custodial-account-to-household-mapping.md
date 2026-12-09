---
title: Custodial account to household mapping
slug: custodial-account-to-household-mapping
category: Trade Compliance
summary: "Compares unmapped custodial accounts against the client household directory by normalizing street addresses, tax identifiers, and account or trust titles. Scores high- and medium-confidence household matches, flags potential multi-household collisions, and splits results into approval and manual-investigation queues."
inputs:
  - "Daily unmapped custodial account feed (custodian, masked account ID, account title, masked last-4 TIN/SSN if permitted, mailing address, rep code)"
  - "Your firm’s active client household directory (household ID, household name, primary/co-client names, mailing addresses, existing mapped accounts)"
  - Matching confidence rules (exact address + last name vs. fuzzy address / trust name match)
outputs:
  - A high-confidence proposed mapping table linking custodial accounts to existing client households
  - "An ambiguous or unmatched account review queue (e.g., new trusts, LLCs, PO boxes, or brand-new prospects not yet in CRM)"
  - Clean data-hygiene summary ready for operations and compliance approval
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [data quality, custodial feeds, households, client records, operations]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Mapping proposals only. Operations or compliance must verify account ownership and approve linking accounts to client households—especially for trusts, estates, or shared addresses."
---

## What it does

Household-level compliance checks—concentration monitoring, annual review tracking, Form ADV delivery, and billing audits—fail silently whenever newly opened custodial accounts sit unmapped in an orphan feed.

Running daily after custodial feeds load, this agent matches unmapped custodial accounts against your client household directory using normalized addresses, owner names, and trust/entity naming patterns, separating slam-dunk high-confidence matches from ambiguous accounts that need human verification.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export newly imported or unmapped custodial accounts alongside your active household directory.
- Mask full SSNs or account numbers before using external assistants—use last-4 identifiers, names, and street addresses for matching.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies both the unmapped custodial account export and household directory are loaded.
2. Normalizes addresses (St./Street, Apt/# formatting, zip+4) and parses account titles (joint tenants, revocable trust, IRA, LLC).
3. Scores candidate household matches: High Confidence (exact normalized street address + matching last name/entity), Medium Confidence (address match with different trust/maiden name, or matching name with moved address), and Unmatched.
4. Flags potential multi-household collisions (e.g., adult children or multi-family office addresses) for extra caution.
5. Outputs separate High-Confidence Approval and Manual Investigation queues.

## Prompt

```text
You are a compliance data-operations analyst supporting an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Match unmapped custodial accounts to existing client households using account titles and normalized addresses, and flag unmatched or ambiguous accounts for human review.

Inputs I will provide:
- Unmapped custodial account list (custodian, masked account ID, account title/registration, mailing address, account type, opened date)
- Active client household directory (household ID, household name, primary/secondary client names, mailing addresses, existing linked accounts)

PRIVACY NOTE: Do not require full SSNs or full account numbers; match on names, normalized addresses, and masked identifiers. If either the custodial account list or the household directory is missing, stop and ask me to upload it or connect the MCP server that holds it before starting. Do not guess household links.

Review steps:
1. Normalize addresses (abbreviations, unit numbers, ZIP codes) and parse individual/trust/entity names from each custodial account title.
2. Search the household directory for matches and assign a confidence tier:
   - High Confidence: Exact normalized address match AND matching primary/co-client surname or trust root name, with only one candidate household.
   - Medium Confidence (Needs Confirmation): Address match with different surname (e.g., spouse/trust/entity) OR exact name match with a newer/different address.
   - Unmatched (New Household / Missing Record): No credible match in the directory.
3. Flag any address shared by multiple unrelated households (e.g., apartment building without unit match, assisted living, or business office) as Medium/Manual Review regardless of name overlap.
4. Present proposed mappings and unmatched exceptions cleanly for operations/compliance sign-off.

Output format:
- Daily Mapping Summary: unmapped accounts reviewed, High-Confidence proposals, Medium/Collision flags, Unmatched accounts
- High-Confidence Proposed Mappings Table (Custodian & Masked Account | Title | Address | Proposed Household ID & Name | Match Rationale)
- Ambiguous & Unmatched Review Queue (with suggested next step: create new household vs. verify trust docs)

Rules:
- Cite exact account titles, addresses, and household IDs behind every proposed match.
- Never apply household mappings automatically without operations or compliance confirmation.
```

## FAQ

### Why can address-only matching without name verification create privacy issues?

Two unrelated clients living in the same apartment building (if unit numbers drop off) or at a shared corporate/CPA address could accidentally get merged into one household—requiring both address and name/entity alignment prevents cross-household data leaks.

### What usually causes unmatched custodial accounts?

Common causes include brand-new client accounts funded before CRM onboarding finished, newly formed revocable trusts or LLCs, and client address changes not yet updated in the CRM.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
