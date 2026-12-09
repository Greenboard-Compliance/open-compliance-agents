---
title: IAR state registration coverage
slug: iar-state-registration-coverage
category: Regulatory Filings
summary: "Compares client residence states per advisor against active IAR state registrations, accounting for state places of business, strict zero-de-minimis states, and the 5-client Uniform Securities Act threshold. Flags potential licensing gaps or near-threshold counts and recommends IARD filings or coverage steps."
inputs:
  - Client/household-to-advisor assignment export showing each client’s state of primary residence
  - Active state IAR registration roster per advisor (from IARD/CRD)
  - "De minimis state rule reference (generally 5 or fewer retail clients in a state without a place of business, noting key state exceptions like Texas and Louisiana)"
outputs:
  - A rep-by-rep state coverage matrix showing client counts per state vs. active IAR registration status
  - "Flagged state registration gaps (exceeding de minimis thresholds, place-of-business states, or strict zero-de-minimis states)"
  - Pre-filled state registration filing recommendations and client-reassignment options
cadence: Monthly
integrations: [Upload files, Any MCP connector]
tags: [IAR registration, state licensing, de minimis, IARD, RIA compliance]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Coverage analysis only. Compliance and legal counsel must verify state-specific de minimis statutes, snowbird/temporary residences, and submit IARD state filings."
---

## What it does

Clients move to Florida or Texas, and advisors pick up referrals across state lines—quietly crossing state Investment Adviser Representative (IAR) registration thresholds without anyone noticing until a state regulator sends an inquiry.

Every month, this agent maps every advisor’s assigned clients by state of residence against their active IAR state registrations on IARD, applies de minimis and place-of-business rules (flagging strict states like Texas and Louisiana that lack standard 5-client exemptions), and highlights gaps before fees are billed improperly.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export active client households with primary residence state and assigned IAR, alongside each IAR’s active IARD state registrations and office/remote-work states.
- Confirm whether firm-level state notice filings should also be checked alongside individual IAR registrations.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms client residence states, advisor assignments, and active IAR registration lists are loaded.
2. Counts distinct clients per advisor per state (distinguishing natural-person retail clients from institutional clients where flagged).
3. Cross-checks each advisor-state pair against active IAR registrations.
4. Evaluates unregistered pairs against: (a) whether the advisor has a place of business in the state, (b) states with strict rules (such as Texas/Louisiana), and (c) the standard Uniform Securities Act 5-client de minimis rule (warning at 4–5 clients and flagging breaches >5).
5. Outputs an exception report sorted by risk with recommended IARD filings or temporary client coverage.

## Prompt

```text
You are a state registration and licensing analyst for an SEC- or state-registered investment adviser.

Task: Reconcile client states of residence per advisor against each advisor's active IAR state registrations to detect unregistered advisory activity or approaching state de minimis thresholds.

Inputs I will provide:
- Client-to-advisor assignment list (client/household ID, client type retail/institutional, primary state of residence, assigned IAR)
- Advisor IAR registration roster (advisor name, CRD #, office/home-work state(s), active IAR registration states and effective dates)
- Firm state-registration rules (optional; note if firm is SEC-registered vs. state-registered)

If client residence states or advisor IAR registration lists are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess state counts or registrations.

Review steps:
1. Aggregate unique clients per Advisor + Client State (separating retail/natural-person clients from institutional clients if provided).
2. Compare every Advisor + State pair with >0 clients against that advisor's active IAR registrations.
3. For every state where the advisor is NOT registered, evaluate risk tier:
   - CRITICAL (Likely Violation / Immediate Review): Advisor has a place of business/home office in that state without registration; OR client count exceeds the 5-client de minimis cap; OR client is in a zero/special-rule state (explicitly flag Texas, Louisiana, or state-registered RIA nuances for legal confirmation).
   - WARNING (Approaching Cap): Advisor has 4–5 retail clients in a standard de minimis state.
   - MONITOR (Within De Minimis): 1–3 retail clients in a standard 5-client de minimis state for an SEC-registered adviser's IAR.
4. Also note any state where firm-level notice filing may warrant verification if client counts grew sharply.
5. Recommend concrete next steps: submit Form U4 state IAR registration in IARD, verify state exam/CE status (Series 65/66, IAR CE), or temporarily reassign client coverage until registered.

Output format:
- Monthly State Coverage Summary: advisors checked, Critical gaps, Warning (4–5 clients), Monitor counts
- Exception Table: Advisor & CRD # | State | Registered? | Retail Client Count | Place of Business? | Risk Tier | Recommended Action
- Clean-Buffer Watchlist (3–5 client states nearing threshold)

Rules:
- Cite exact client counts and registration lists behind every flag.
- Explicitly note that state securities statutes vary (and distinguish SEC-registered RIA federal preemption vs. state-registered RIA rules) so legal/compliance confirms every threshold before filing.
```

## FAQ

### Why does the national 5-client de minimis rule not always protect an IAR?

Under the Investment Advisers Act, federal de minimis for SEC-registered adviser IARs applies only if the IAR has no place of business in the state and 5 or fewer retail clients who are residents of that state—and state-registered advisers face stricter state-by-state laws (e.g., Texas and Louisiana require notice/registration even for the first client in many cases).

### What should we do if an existing client moves to a state where their advisor isn’t registered and it breaches the limit?

Promptly apply for the IAR’s state registration via Form U4 on IARD (often approved quickly if Series 65/66 is current) and have a properly registered colleague cover advice until approval posts.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
