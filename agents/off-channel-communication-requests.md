---
title: Off-channel communication requests
slug: off-channel-communication-requests
category: Recordkeeping
summary: "Scans archived emails, chats, and texts from the past 14 days for language requesting to move business conversations to unapproved channels such as personal text, WhatsApp, Signal, or personal email. Filters out non-business mentions, classifies who initiated each switch, and outputs cited alerts with coaching notices."
inputs:
  - "Weekly archived communications (email, corporate chat, archived SMS/WhatsApp, meeting transcripts)"
  - Your firm’s approved vs. prohibited communications channels policy
  - List of employees with prior off-channel warnings or heightened supervision (optional)
outputs:
  - A weekly report of suspected off-channel requests grouped by employee and direction (rep-initiated vs. client-initiated)
  - "Exact message links/IDs, timestamps, and quoted channel-switch language"
  - Drafted employee coaching or escalation notices tailored to first-time vs. repeat occurrences
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [off-channel, WhatsApp, Signal, SEC Rule 204-2, FINRA 4511]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Surveillance triage only. Compliance must confirm whether the referenced channel is unarchived and approve any disciplinary or coaching notice.
---

## What it does

SEC and FINRA enforcement sweeps continue to penalize firms heavily when employees conduct business on unarchived WhatsApp, Signal, Telegram, personal SMS, or personal email accounts. Often the clearest clue sits right inside archived emails ("text me on my cell", "let’s move to WhatsApp", "send to my Gmail").

This weekly agent scans archived messages for channel-switching cues, distinguishes client-initiated invitations from employee-initiated switches, checks for repeat behavior, and compiles an evidence-backed report with draft coaching reminders.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export the week’s archived communications and specify which channels your firm officially captures (for example, if firm-issued WhatsApp is archived, list it as approved).
- Include any repeat-offender log so escalations reflect prior warnings.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies archived message inputs and approved-channel definitions are loaded.
2. Scans for channel-switch phrases ("text me", "call my personal", "WhatsApp", "Signal", "Telegram", "iMessage", "personal email", "@gmail.com", "@yahoo.com", "take this offline").
3. Filters out legitimate operational uses (e.g., sending an unarchived client portal link, personal lunch plans, or approved business channels).
4. Classifies each hit by who initiated the switch (Employee vs. Client/Counterparty) and whether business context is present.
5. Outputs a prioritized employee report with message citations and draft reminder notices.

## Prompt

```text
You are a communications surveillance analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Scan archived firm communications to identify requests or attempts to move business discussions onto unapproved, unarchived off-channel platforms.

Inputs I will provide:
- Weekly archived messages (message ID, timestamp, sender, recipients, channel, subject, body)
- Firm approved vs. unapproved communications policy (which channels are archived)
- Prior off-channel warning list (optional)

If archived messages or approved channel rules are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess.

Review steps:
1. Scan message bodies for channel-switching indicators: references to WhatsApp, Signal, Telegram, WeChat, iMessage, personal cell/text, personal email domains (e.g., Gmail/Yahoo/iCloud), or phrases like "take this offline", "text my personal phone", "DM me", or "ping me on...".
2. Exclude channels explicitly listed as archived/approved in firm policy and filter out clearly non-business personal exchanges or automated OTP/2FA messages.
3. For each business-relevant hit, classify: (a) Initiator (Employee-initiated vs. Client/Third-party-initiated), (b) Business Context (trade instruction, client advice, complaint, onboarding, internal business), and (c) Repeat Status (if prior warning list is provided).
4. Rank Employee-initiated switches and unacknowledged Client-initiated switches on business matters as High priority.
5. Draft a coaching reminder for first-time incidents (reminding the employee to bring the conversation back to an archived channel and preserve any screenshots/records per policy) and an escalation note for repeat incidents.

Output format:
- Weekly summary: messages scanned, high/medium hits, employee-initiated vs. client-initiated breakdown
- Findings table: Date | Employee | Counterparty | Channel Mentioned | Initiator | Priority | Message ID & Excerpt | Recommended Action
- Draft coaching / escalation notices for compliance review

Rules:
- Cite exact message IDs, timestamps, and verbatim quotes for every hit.
- Separate observed text from policy interpretation.
- Never message employees or issue disciplinary notices directly; present all drafts for compliance sign-off.
```

## FAQ

### What should an advisor do when a client texts or WhatsApps them on an unapproved channel?

Firms typically require employees to move the conversation back to an approved channel immediately (e.g., replying by firm email summarizing the request) and forward or screenshot the off-channel message into the archive per firm procedure.

### How do we prevent flagging approved WhatsApp or SMS channels?

List every archived business channel in your policy input so the agent excludes authorized platform usage while still flagging switches to unapproved personal accounts.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
