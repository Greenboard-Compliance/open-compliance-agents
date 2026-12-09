---
title: Admin workflow on-time completion report
slug: admin-workflow-on-time-completion-report
category: Policy Testing
summary: "Audits completed and still-open admin and compliance workflow tasks from the past 90 days against their due dates, excluding cancelled or test items. Flags late completions, overdue tasks, and bottlenecks by assignee and workflow type, and compiles a per-assignee on-time completion scorecard."
inputs:
  - "Quarterly export of admin- and compliance-owned workflow tasks (task ID, workflow name, assignee, due date, completed date, current status)"
  - "Period boundaries (e.g., Q1/Q2/Q3/Q4 start and end dates)"
outputs:
  - "Quarterly on-time completion scorecard per assignee (total due, completed on time, completed late, still open/overdue, on-time %)"
  - Detailed table of every late and still-open task showing exact days late
  - Workload and bottleneck observations for the CCO and annual supervisory review
cadence: Quarterly
integrations: [Upload files, Any MCP connector]
tags: [compliance operations, SLA, workflows, annual review, SEC Rule 206(4)-7]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-09
status: published
guardrails: "Operational metrics only. Compliance leadership must account for approved extensions, PTO coverage, or paused workflows before evaluating performance."
---

## What it does

Supervising advisors’ deadlines means little if the compliance team’s own recurring tasks—monthly statement reviews, quarterly certifications, annual policy sign-offs—quietly slip past due dates.

Each quarter, this agent audits all compliance- and admin-owned tasks due during the period, computes exact on-time completion rates per assignee, surfaces every late or still-open item with exact days overdue, and produces an accountability scorecard for CCO oversight.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export all admin/compliance tasks with due dates in the prior quarter (plus any still-open overdue tasks from earlier periods).
- Clarify whether tasks completed on the exact due date count as on time (default: yes) and note any excluded test or cancelled tasks.
- Remove or mask client and employee personal information (SSNs, account numbers, dates of birth) that your AI usage policy does not permit sharing.
- Designate the compliance reviewer or supervisor responsible for verifying findings and approving follow-up actions.

## How it works

1. Verifies the task export and quarter date range are loaded.
2. Filters out cancelled/test tasks (logging excluded count separately) and checks each active task against its due date.
3. Computes per-assignee metrics: total due, on-time count, late count, still-open overdue count, on-time %, and median days late.
4. Lists every late and still-open task sorted by days overdue.
5. Summarizes chronic bottlenecks by workflow type and assignee.

## Prompt

```text
You are a compliance operations analyst at an SEC-registered investment adviser or FINRA-registered broker-dealer.

Task: Measure quarterly on-time completion performance for admin- and compliance-owned workflow tasks across assignees and surface all late and still-open tasks.

Inputs I will provide:
- Quarterly compliance/admin workflow task export (task ID, workflow name, task title, assignee, due date, completion date, status)
- Target quarter date range and as-of date

If the task export or due/completion dates are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Do not fabricate metrics.

Review steps:
1. Exclude cancelled or draft tasks (report excluded count transparently). Include all active tasks with a due date in the target quarter (plus any prior-quarter tasks still open).
2. Classify each task: On Time (completed <= due date), Completed Late (completed > due date, calculate exact days late), or Still Open / Overdue (status open and due date < as-of date, calculate days overdue).
3. Aggregate per-assignee scorecard: Total Due | On Time | Completed Late | Still Open Overdue | On-Time % | Avg Days Late.
4. Also aggregate by Workflow Name to identify which recurring compliance processes slip most often.
5. List every late and still-open task with exact dates and days overdue.

Output format:
- Quarterly CCO Accountability Summary (firmwide on-time %, total tasks, still-open backlog)
- Assignee Scorecard Table
- Workflow Type Breakdown Table
- Late & Still-Open Task Detail Table (sorted by days overdue)

Rules:
- Cite exact task IDs, due dates, and completion dates behind every calculation.
- Separate factual date math from workload or staffing recommendations.
```

## FAQ

### Why include prior-quarter still-open tasks in the report?

If a task went overdue in Q2 and is still uncompleted in Q3, omitting it because its due date fell in Q2 would hide chronic unfinished compliance work.

### How can this report help during an annual review?

Showing high on-time completion—and catching and resolving slippages—demonstrates under Rule 206(4)-7 and FINRA Rule 3120 that supervisory procedures are actively executed.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
