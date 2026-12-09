---
title: Workflows with no owner
slug: workflows-with-no-owner
category: Employee Monitoring
summary: "Checks active compliance workflows and recurring tasks against the active employee roster across primary owners, fallback assignees, and escalation reviewers. Flags blank owners, deactivated or terminated assignees, and extended leaves, and proposes qualified replacement owners based on domain and licensing."
inputs:
  - "Active compliance workflows and scheduled task definitions (workflow ID, name, category, owner/assignee, reviewers, status)"
  - "Current active employee / compliance team roster (name, email, role, employment status Active/Terminated/Leave)"
  - "Backup/department ownership mapping (e.g., Trading tasks -> Chief Compliance Officer or Trading Principal)"
outputs:
  - "A weekly list of active workflows and recurring tasks with blank assignees, inactive/terminated owners, or deactivated reviewers"
  - Proposed replacement owners mapped by compliance domain and role
  - Drafted reassignment checklist for admin approval
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [workflows, offboarding, access governance, compliance operations]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: Audit and assignment proposals only. A compliance administrator must verify role qualifications (such as FINRA principal licenses) before reassigning supervision workflows.
---

## What it does

When a compliance analyst leaves the firm or a workflow is duplicated during setup, active recurring jobs can end up with no owner or assigned to a deactivated user—causing critical alerts to land in an unmonitored queue or fall back to whoever built the rule months ago.

Every week, this agent cross-checks all active workflows, review queues, and scheduled alerts against your active employee roster, flags every orphaned or deactivated-owner workflow, and proposes qualified replacement owners for immediate admin approval.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export active workflows/recurring tasks alongside your current HR/user roster showing active vs. terminated/leave statuses.
- Provide a fallback owner mapping by compliance category (including any principal-licensing requirements for BD supervision).
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Confirms both the active workflow list and active employee roster are loaded.
2. Checks every workflow’s primary owner, fallback assignee, and escalation reviewers against active users.
3. Flags workflows with blank owners, terminated/deactivated users, or users currently on extended leave.
4. Maps each orphaned workflow to a recommended active replacement owner based on domain and role (noting if a Series 24/principals license is needed).
5. Outputs a prioritized reassignment queue for admin approval.

## Prompt

```text
You are a compliance operations analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Audit all active compliance workflows, scheduled runs, and review queues to identify any with no assigned owner or assigned to a terminated, deactivated, or on-leave user, and propose replacement owners.

Inputs I will provide:
- Active workflow and recurring task definitions (workflow ID, name, domain/category, cadence, primary owner, backup/escalation reviewers, status)
- Current user/employee roster (name, email, role, licenses, status Active/Terminated/Deactivated/On Leave)
- Domain fallback owner preferences (optional)

If either the workflow export or the active user roster is missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not guess user statuses.

Review steps:
1. Inspect every active workflow, including primary owner, task assignees, and escalation/approval recipients.
2. Flag every item where a field is: (a) Blank/Unassigned, (b) Assigned to a Terminated/Deactivated user, (c) Assigned to a user on Extended Leave with no active backup, or (d) Assigned to an unknown user not on the active roster.
3. Prioritize by criticality and cadence (Daily/Real-time surveillance workflows highest).
4. Propose a qualified replacement owner for each orphaned workflow using the domain mapping and user roles (flagging FINRA principal-registration checks where supervision applies).
5. Prepare a clean reassignment action list for admin approval.

Output format:
- Weekly ownership summary: active workflows audited, healthy count, unassigned count, inactive-owner count
- Orphaned Workflow Table: Workflow ID | Name | Cadence | Issue (Blank / Terminated / Leave) | Current Named User | Proposed New Owner | Licensing/Role Note

Rules:
- Cite exact workflow IDs and roster statuses.
- Never reassign workflows automatically; present proposals for compliance admin approval.
```

## FAQ

### Why check backup reviewers and escalation recipients in addition to primary owners?

If the primary owner goes on PTO or an escalation triggers, a workflow pointing to a departed supervisor silently breaks your escalation chain.

### What should happen when a FINRA-registered principal departs?

Verify the replacement supervisor holds the required principal registration (e.g., Series 24, Series 9/10, or Series 26) before reassigning supervisory sign-off workflows.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
