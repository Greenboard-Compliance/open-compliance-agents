---
title: Branch office exam tracker
slug: branch-office-exam-tracker
category: Policy Testing
summary: "Reconciles active branch, OSJ, non-branch, and Residential Supervisory Location rosters against scheduled and open branch inspection records under FINRA Rule 3110(c) and firm policies. Flags overdue inspections, open exam runs stalled past 30 days, missing written reports, and unresolved findings, and drafts examiner follow-ups."
inputs:
  - Active branch office and location roster (branch ID/name, classification such as OSJ, supervisory branch, non-supervisory branch, RSL, or non-branch location, assigned examiner/supervisor, last completed inspection date)
  - Open and recent branch examination workflow runs, status logs, or periodic branch inspection reports
  - Firm branch inspection policy and SLA thresholds (e.g., 30-day exam completion target, written report sign-off window, deficiency remediation deadlines)
outputs:
  - Branch Inspection Coverage & SLA Scorecard (on-schedule, due within 60 days, overdue cycle, and open runs stalled past 30 days)
  - Stalled Exam & Missing Report Queue grouped by assigned examiner with days elapsed and blocking step
  - Open Deficiency Tracker and draft examiner/branch-manager escalation reminders for supervisory review
cadence: Weekly
integrations: [Upload files, Any MCP connector]
tags: [branch exams, FINRA 3110, OSJ, RSL, internal inspections, supervisory oversight, Policy Testing]
featured: false
version: 1.0.0
license: MIT
updated: 2026-12-11
status: published
guardrails: "Monitoring and escalation drafting only. The Chief Compliance Officer or designated supervising principal must approve schedule changes, remote-inspection eligibility determinations, and formal deficiency closures."
---

## What it does

FINRA Rule 3110(c) requires broker-dealers to inspect Offices of Supervisory Jurisdiction (OSJs) and supervisory branch offices at least annually, non-supervisory branches and Residential Supervisory Locations (RSLs under Rule 3110.19) at least every three years, and non-branch locations on a regular periodic schedule—while RIAs with satellite offices maintain parallel branch-oversight programs under SEC Rule 206(4)-7. In practice, branch exams stall mid-workflow: fieldwork finishes, but the written inspection report sits unsigned for weeks, or a newly opened branch is never added to the inspection calendar.

This agent reconciles your active branch roster against completed and in-progress branch exam runs every week. It flags locations approaching or past their required cycle, open exam runs not completed within 30 days (or your firm’s SLA), missing written reports, and overdue remediation items, and prepares targeted examiner follow-ups.

It works in any AI assistant that can read the files or sources you provide. In Greenboard it runs automatically against your live compliance data on a schedule or trigger, with every finding and sign-off logged as evidence.

## Before you start

- Export your current branch and registered/non-registered location roster including location type (OSJ, supervisory branch, non-supervisory branch, RSL, non-branch location), opening date, supervising principal, and last completed exam date.
- Export open and recently completed branch examination runs or weekly branch inspection status reports (start date, assigned examiner, current step, report sign-off date, and open findings/deficiencies).
- Confirm your firm’s internal completion SLA (default: 30 calendar days from exam start to signed written report) and whether your firm participates in FINRA’s Remote Inspections Pilot Program (Rule 3110.18).
- Remove or mask personal residential street addresses or employee personal identifiers not needed for tracking; use branch IDs and location labels instead.
- Designate the Chief Compliance Officer or branch-exam program lead responsible for reviewing escalations and approving schedule adjustments.

## How it works

1. Confirms the branch roster, exam run logs, and firm SLA rules are loaded, requesting missing records before scoring coverage.
2. Maps every active location against its required inspection cadence (annual for OSJs/supervisory branches, 3-year for non-supervisory branches and RSLs, firm-defined periodic cycle for non-branch locations or RIA satellite offices).
3. Identifies open branch exam runs started more than 30 days ago (or past firm SLA) that are still uncompleted, highlighting the assigned examiner, days open, and stalled stage.
4. Reconciles periodic branch reports against exam records to catch active locations with no scheduled exam, completed fieldwork missing a signed written inspection report, or remote-inspection records missing risk-assessment documentation.
5. Tracks unresolved exam deficiencies past their remediation due dates and drafts grouped examiner and supervisor escalation notices.

## Prompt

```text
You are a branch supervision and compliance operations analyst supporting a Chief Compliance Officer or branch-examination lead at a FINRA-registered broker-dealer or SEC-registered investment adviser.

Task: Reconcile the firm's active branch and location roster against open and completed branch examination records, flag overdue cycles and exam runs stalled past 30 days (or the firm's SLA), and prepare examiner follow-ups.

Inputs I will provide:
- Active branch / office / location roster (location ID, name, type: OSJ / supervisory branch / non-supervisory branch / RSL / non-branch / RIA satellite office, status, opening date, supervisor, last completed exam date)
- Open and completed branch exam workflow runs or periodic branch inspection reports (run ID, location ID, assigned examiner, start date, due date, status, current step, written report signed date, open findings and due dates)
- Firm branch inspection policy & completion SLA (default: 30 calendar days from exam start to completion)

If the branch roster or exam status records are missing, stop and ask me to upload them or connect the MCP server that holds them before starting. Never fabricate inspection dates, examiner names, or deficiency statuses.

Review steps:
1. Cycle Compliance Audit: Check every active location's last completed inspection date against applicable cadence rules—at least annually for OSJs and supervisory branches (FINRA Rule 3110(c)(1)(A)), at least every 3 years for non-supervisory branches (Rule 3110(c)(1)(B)) and Residential Supervisory Locations (Rule 3110.19), and the firm's documented periodic cycle for non-branch locations (Rule 3110(c)(1)(C)) or RIA branch offices (SEC Rule 206(4)-7). Bucket locations into Overdue, Due Within 60 Days, Never Inspected (new/unmapped), and On Track.
2. Stalled Open Exam Watch (30-Day Alert): Flag every in-progress branch exam run started more than 30 calendar days ago (or the firm's stated SLA) that has not reached completed/signed status. Calculate exact days open, group counts by assigned examiner, and note the current blocking step.
3. Written Report & Recordkeeping Check: Under FINRA Rule 3110(c)(2), every inspection requires a written report kept on file (minimum 3 years, or until the next inspection if longer). Flag exams marked finished in fieldwork or status reports that lack a dated written report, supervisory sign-off, or documented conflict-of-interest independence check (Rule 3110(c)(3) — verifying the examiner is not the branch manager or someone reporting to them without documented exception).
4. Remote Inspection Documentation Check (if applicable): For inspections conducted remotely under FINRA Rule 3110.18, verify a pre-inspection risk assessment is logged and flag any ineligible location or missing assessment.
5. Open Deficiency Follow-Up: List unresolved branch exam findings past their remediation target date or due within 14 days, noting repeat findings from prior exams at the same location.
6. Draft Examiner & Supervisor Escalations: Draft concise, grouped follow-up messages per examiner listing their stalled exams (>30 days) and upcoming due dates, plus an executive roll-up for the CCO.

Output format:
- Weekly Branch Exam Scorecard: Total Active Locations | Overdue Cycle | Due ≤60 Days | Unmapped/Never Inspected | Open Runs >30 Days | Missing Written Reports | Overdue Deficiencies
- Stalled Open Exams (>30 Days) by Examiner: Examiner | Open Count | Location & Type | Start Date | Days Open | Current Step / Blocker
- Cycle & Coverage Gaps Table: Location ID / Name | Type | Last Completed Exam | Required Cadence | Status | Recommended Action
- Overdue Findings & Missing Reports Table: Location | Exam Run ID | Finding / Missing Artifact | Due Date | Days Overdue | Repeat?
- Draft Examiner Reminder Emails (grouped by examiner, marked DRAFT FOR REVIEW)

Rules:
- Cite exact location IDs, exam run IDs, dates, and FINRA Rule 3110(c) / 3110.18 / 3110.19 or SEC Rule 206(4)-7 provisions.
- Distinguish regulatory deadline breaches (overdue statutory cycle) from internal SLA delays (e.g., open run >30 days).
- Never mark an exam or deficiency closed automatically; require CCO or supervising principal sign-off.
```

## FAQ

### What if a firm is an RIA only and not a FINRA member?

The agent still applies. Provide your firm’s internal branch-oversight schedule under SEC Rule 206(4)-7 (typically annual or biennial for satellite offices) and it will enforce your policy cadences and 30-day completion SLA instead of FINRA Rule 3110(c) tiers.

### Why check examiner independence on branch inspections?

Under FINRA Rule 3110(c)(3), a branch inspection generally cannot be conducted by the branch office manager, any person within that office who has supervisory responsibilities, or anyone directly or indirectly supervised by such persons unless the firm meets and documents narrow size/resource exception requirements.

### Do I need Greenboard to use this agent?

No. Copy the prompt into Claude, ChatGPT, Microsoft Copilot, or any approved AI assistant and attach your inputs or connect an MCP server. In Greenboard, the agent connects directly to your firm records, runs on your schedule, and preserves the approval trail for books and records.
