---
title: Sanctions and AML diligence screening
slug: sanctions-and-aml-diligence-screening
category: Policy Testing
summary: "Compares recent OFAC sanctions updates, PEP watchlists, and adverse media alerts against open client, beneficial-owner, and counterparty AML diligence files. Flags newly relevant potential matches, stale CIP or CDD records, and unresolved escalations, and drafts a structured AML Officer review brief."
inputs:
  - Open client, prospective-client, beneficial-owner, and counterparty AML/CIP/CDD diligence files (legal names, aliases, DOBs/TINs or entity jurisdictions, controlling persons)
  - Recent OFAC SDN and Consolidated Sanctions List updates, PEP lists, or adverse media screening exports
  - Firm AML Compliance Program and escalation policy (match-scoring rules, SAR/blocking escalation contacts, periodic refresh intervals)
outputs:
  - Daily Sanctions & AML Screening Summary (total entities screened, exact/high-confidence hits, fuzzy/alias review hits, cleared false positives)
  - Potential Match Queue citing entity name, matched list entry, shared identifiers, adverse-media source, and recommended disposition
  - Draft AML Compliance Officer escalation memo and customer-information verification requests for human sign-off
cadence: Daily
integrations: [Upload files, Any MCP connector]
tags: [OFAC, sanctions, AML, PEP, adverse media, FINRA 3310, BSA, CDD, CIP]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-11
status: published
guardrails: "Screening triage and draft brief only. The AML Compliance Officer must verify any potential sanctions, PEP, or adverse-media match before freezing assets, rejecting onboarding, filing an OFAC report, or submitting a SAR."
---

## What it does

Sanctions lists and adverse-media reports change every day, while client and counterparty AML diligence files often sit static between onboarding and periodic refresh reviews. A newly designated beneficial owner, affiliated entity, or PEP can go unnoticed until an examination or wire rejection surfaces it.

This agent compares recent OFAC SDN and Consolidated Sanctions updates, PEP data, and adverse-media feeds against your open client, onboarding, and counterparty AML diligence records. It separates high-confidence identifier matches from name-collision noise, flags stale CIP/CDD files missing beneficial-ownership details, and packages cited escalation briefs for the AML Compliance Officer.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your current open AML/CIP/CDD diligence roster (clients, prospects in onboarding, 25%+ beneficial owners, control persons, and high-risk counterparties) with available secondary identifiers (country, year of birth, entity jurisdiction, or known aliases).
- Include the latest OFAC SDN / Consolidated Sanctions update feed or screening alert export, plus any adverse-media or PEP screening summaries you want cross-checked.
- Attach your firm’s written AML program (e.g., FINRA Rule 3310 / BSA procedures) specifying risk tiers, PEP approval requirements, and refresh cadences.
- Remove or mask sensitive government ID numbers (full SSNs, passport numbers) that your AI usage policy does not permit sharing; keep country, birth year, and entity registration state for disambiguation.
- Designate the AML Compliance Officer (AMLCO) responsible for reviewing potential hits and making any blocking, onboarding, or SAR determinations.

## How it works

1. Verifies that the diligence roster and sanctions/adverse-media inputs are loaded, requesting missing files before drawing conclusions.
2. Normalizes entity and individual names (handling DBA aliases, transliterations, middle initials, and corporate suffixes) and compares them against new or updated OFAC, PEP, and adverse-media entries.
3. Cross-checks secondary identifiers (jurisdiction, birth year, address, affiliated principals) to classify each hit as **High-Confidence Match**, **Needs Identifier Verification**, or **Likely False Positive (Name Collision)**.
4. Flags open diligence files missing required CDD/beneficial-ownership fields or overdue for risk-tier periodic refresh.
5. Compiles a cited screening summary, prioritized escalation queue, and draft AMLCO review memo—never taking blocking or filing actions on its own.

## Prompt

```text
You are an Anti-Money Laundering (AML) and sanctions compliance analyst supporting an AML Compliance Officer at a FINRA-registered broker-dealer, SEC-registered investment adviser, or private fund manager.

Task: Screen open client, onboarding, beneficial-owner, and counterparty AML diligence records against recent OFAC sanctions updates, PEP lists, and adverse media alerts, and prepare a cited triage brief for AMLCO review.

Inputs I will provide:
- Open AML / CIP / CDD diligence roster (client/entity legal names, aliases, beneficial owners, control persons, jurisdiction/country, year of birth or formation, risk tier, last refresh date)
- Recent OFAC SDN / Consolidated Sanctions List changes, PEP updates, and/or adverse media alerts
- Firm AML Compliance Program rules (match-review criteria, PEP escalation policy, periodic CDD refresh intervals)

If the diligence roster or the sanctions/adverse-media source is missing, stop and ask me to upload the files or connect the MCP server that holds them before screening. Never fabricate sanctions entries, adverse media, or client identifiers.

Screening steps:
1. Name & Alias Normalization: Normalize legal names, DBAs, common transliterations, and corporate suffixes across clients, beneficial owners, and control persons before matching.
2. Sanctions & Watchlist Matching: Compare every in-scope person and entity against the provided OFAC SDN / Consolidated Sanctions updates (31 CFR Part 501) and PEP lists. Also flag entities owned 50% or more in the aggregate by blocked persons when ownership data is provided.
3. Adverse Media Triage: Match adverse-media hits for financial crime indicators (fraud, money laundering, corruption, bribery, sanctions evasion, regulatory bars, criminal indictments) while filtering out unrelated press or obvious name collisions.
4. Confidence Scoring & Disambiguation: Classify each hit using secondary identifiers (jurisdiction, birth year, industry, related individuals):
   - High-Confidence Match (name + at least one corroborating identifier, or exact sanctions match requiring immediate AMLCO hold)
   - Needs Verification (plausible name match with missing or partial secondary identifiers)
   - Likely False Positive (clear identifier mismatch—state the exact mismatch so reviewers can clear it cleanly)
5. Diligence Hygiene Check: Flag open diligence files missing beneficial-ownership/control-person details (31 CFR 1010.230), missing secondary identifiers needed to clear fuzzy hits, or past the firm's periodic refresh schedule under FINRA Rule 3310 / BSA standards.
6. Draft AMLCO Review Brief: Produce a concise escalation summary for High-Confidence and Needs Verification items plus targeted follow-up questions to request clarifying IDs from onboarding or relationship teams.

Output format:
- Executive Screening Summary: total records screened, list/feed date covered, High-Confidence hits, Needs Verification hits, Likely False Positives, stale/incomplete diligence files
- Potential Match Table: Record ID / Name | Role (Client / Beneficial Owner / Counterparty) | Matched List or Media Source | Match Confidence | Corroborating or Conflicting Identifiers | Recommended AMLCO Action
- Diligence Gaps & Overdue Refreshes Table: Record ID / Name | Risk Tier | Missing Field or Last Refresh Date | Policy Reference
- Draft AMLCO Escalation Memo & Identifier Request Questions (marked DRAFT — FOR AMLCO REVIEW ONLY)

Rules:
- Cite exact record IDs, OFAC list entry IDs or publication dates, and adverse-media headlines/dates for every hit.
- Separate observed facts from disposition recommendations.
- Never instruct a team to tip off a customer about a potential SAR (31 CFR 1023.320 confidentiality) or execute a block/reject without AMLCO and legal sign-off.
```

## FAQ

### Does this agent replace a dedicated OFAC sanctions screening engine?

No. Use it to triage screening exports, cross-check newly published list changes against open diligence files, document false-positive rationales, and surface stale CDD records—not as a substitute for your firm’s primary BSA/OFAC screening system of record.

### Why does the prompt warn against tipping off customers?

Under the Bank Secrecy Act (31 CFR 1023.320), disclosing the existence or consideration of a Suspicious Activity Report (SAR) is prohibited. Any follow-up questions drafted for relationship teams must ask only for routine CIP/CDD verification details and be approved by the AMLCO first.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
