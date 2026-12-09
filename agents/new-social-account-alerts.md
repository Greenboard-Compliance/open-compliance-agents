---
title: New social account alerts
slug: new-social-account-alerts
category: Marketing Review
summary: "Inspects newly submitted or linked employee social media accounts from the past 14 days across LinkedIn, X, Instagram, TikTok, and Facebook against the firm’s social media policy and rep registration status. Flags ineligible platforms, missing bio disclosures, or unverified archiving, and drafts a setup checklist."
inputs:
  - "The new social account connection event (employee name, role/registration, platform, handle/URL, timestamp)"
  - Your firm’s social media policy and approved platforms list
  - Employee’s existing approved social accounts and supervisory heightening status (optional)
outputs:
  - "An immediate compliance alert summarizing the employee, platform, handle, and policy fit"
  - "A pre-connection verification checklist (business vs. personal, archiving hookup, required bio disclosures)"
  - Drafted welcome/approval or restriction notice to the employee for compliance sign-off
cadence: On event
integrations: [Upload files, Any MCP connector]
tags: [social media, archiving, SEC Rule 204-2, FINRA 2210, onboarding]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Triage and draft notices only. A compliance reviewer must approve the account for business use and confirm archiving capture is active.
---

## What it does

When an employee links a new LinkedIn, X, Instagram, Facebook, or TikTok profile—or opens a new DBA channel—compliance needs to verify archiving coverage, bio disclosures, and whether the platform is permitted under firm policy.

Triggered on each new account connection, this agent cross-checks the platform and employee role against your social media policy, verifies required registration/ADV/FINRA disclosures for the profile bio, and prepares an approval checklist and employee instruction draft.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Provide the account connection payload and your firm’s social media policy (approved platforms, bio disclosure text, archiving requirements).
- Include the employee’s role (IAR, RR, marketing, admin) so disclosure templates match registration status.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Validates the account connection details and firm social media policy.
2. Checks whether the platform is permitted for business use and whether the employee has prior approved accounts.
3. Verifies required bio disclosure language based on the employee’s registration (RIA vs. BD vs. dual-registered).
4. Checks archiving readiness and whether static profile changes require pre-approval.
5. Outputs a compliance review alert and a ready-to-send employee setup checklist.

## Prompt

```text
You are a marketing and communications compliance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Review a newly connected employee social media account and prepare the compliance approval checklist and employee guidance.

Inputs I will provide:
- New social account event (employee name, title/role, registrations, platform, profile URL/handle, connection timestamp)
- Firm social media policy (permitted platforms, archiving rules, required bio/profile disclosures)
- Employee's existing registered social accounts (optional)

If the connection details or firm social policy are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess policy rules.

Review steps:
1. Verify whether the platform (e.g., LinkedIn, X, Instagram, TikTok, Facebook, YouTube) is permitted under firm policy for the employee's role.
2. Check whether the profile appears to be a duplicate, DBA/team brand account, or personal account requiring special handling.
3. Generate the exact bio/profile disclosure requirements applicable to the employee's registration status (RIA, BD, or dual-registered, plus FINRA BrokerCheck link if applicable).
4. List verification steps required before business use: archive capture verification, pre-approval of static profile sections (headline, bio, banner), and prohibition on unapproved DMs/off-channel messaging.
5. Draft a concise confirmation or restriction email for the compliance officer to send the employee.

Output format:
- Compliance alert summary: Employee | Role | Platform | Profile URL | Policy Status (Permitted / Restricted / Needs Clarification)
- Pre-approval verification checklist
- Draft employee notice with required bio disclosure text

Rules:
- Cite the exact policy provisions and event fields behind each check.
- Separate factual event data from compliance judgment.
- Never authorize business use or message the employee directly without compliance sign-off.
```

## FAQ

### Why must static profile bios be checked before an account is cleared for business use?

Under SEC Marketing Rule and FINRA Rule 2210, an advisor’s social media bio, specialties, and titles are static advertising content that must be accurate, non-misleading, and properly disclosed.

### What about direct messages on platforms like LinkedIn or Instagram?

Direct messages used for business are subject to SEC Rule 204-2 and FINRA Rule 4511 recordkeeping; if your archive connector does not capture DMs on a given platform, your policy notice should prohibit business DMs there.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
