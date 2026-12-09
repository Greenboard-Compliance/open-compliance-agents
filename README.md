# Open Compliance Agents

An open-source library of **70 AI compliance agents** across **17 compliance domains** for SEC-registered investment advisers, FINRA-registered broker-dealers, private funds, and financial institutions.

Browse the full interactive library, copy prompts with one click, or run them directly in your assistant at **[greenboard.com/agents](https://www.greenboard.com/agents)**.

## How to use these agents

Every file in [`agents/`](agents) contains a self-contained, portable prompt under `## Prompt`:

- **In Claude, ChatGPT, Microsoft Copilot, or any AI assistant:** Copy the prompt, attach your exported compliance records (or connect an MCP server), and review the citations and draft outputs before acting.
- **In Greenboard:** Every agent runs on a schedule or trigger against your firm's live compliance data—archives, policies, disclosures, trading feeds, and vendor records—with approvals and audit trails retained for books and records.

> **Disclaimer:** These prompts are educational and operational compliance aids, not legal advice. Every compliance determination, regulatory filing, client communication, and supervisory sign-off must be reviewed and approved by qualified firm personnel.

## Agent catalog

### Marketing & advertising (7)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Common issues in submitted marketing](https://www.greenboard.com/agents/common-issues-in-submitted-marketing) ([source](agents/common-issues-in-submitted-marketing.md)) | Weekly | Weekly agent that groups findings from recent marketing review submissions to surface recurring rep mistakes and draft targeted training points. |
| [Content review turnaround report](https://www.greenboard.com/agents/content-review-turnaround-report) ([source](agents/content-review-turnaround-report.md)) | Monthly | Monthly agent that measures marketing review turnaround times from submission to final decision by reviewer, content type, and stage to surface bottlenecks. |
| [Live website drift check](https://www.greenboard.com/agents/website-change-archive) ([source](agents/website-change-archive.md)) | Weekly | Weekly agent that compares your live public website against the last approved version, flags changed copy, performance claims, or removed disclosures, and routes unapproved edits for review. |
| [Marketing review rule tuner](https://www.greenboard.com/agents/marketing-review-rule-tuner) ([source](agents/marketing-review-rule-tuner.md)) | Weekly | Weekly agent that analyzes reviewer overrides and comments on marketing pieces and proposes concrete updates to your marketing review rules and checklists. |
| [New social account alerts](https://www.greenboard.com/agents/new-social-account-alerts) ([source](agents/new-social-account-alerts.md)) | On event | Event-driven agent that flags whenever an employee connects a new social media account (LinkedIn, X, Instagram, TikTok, Facebook), checks policy eligibility, and drafts approval steps. |
| [Unapproved event promotion](https://www.greenboard.com/agents/unapproved-event-promotion) ([source](agents/unapproved-event-promotion.md)) | Weekly | Weekly agent that scans outbound emails and social posts for promoted webinars, seminars, and client events and flags any without an approved marketing submission. |
| [Unapproved social media posts](https://www.greenboard.com/agents/unapproved-social-media-posts) ([source](agents/unapproved-social-media-posts.md)) | Daily | Daily agent that compares posts published on linked employee and firm social accounts against approved marketing submissions and flags unapproved posts. |

### Communications surveillance (7)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Archive and content review rule tuner](https://www.greenboard.com/agents/archive-review-rule-tuner) ([source](agents/archive-review-rule-tuner.md)) | Weekly | Weekly agent that analyzes reviewer dispositions across your communications archive to identify noisy lexicon and AI rules, propose tuning edits, and spot missed risk patterns. |
| [Archive flag trends report](https://www.greenboard.com/agents/archive-flag-trends-report) ([source](agents/archive-flag-trends-report.md)) | Quarterly | Quarterly agent that aggregates communications surveillance flag volume by rule, channel, team, and reviewer outcome for CCO oversight and annual review files. |
| [Off-channel communication requests](https://www.greenboard.com/agents/off-channel-communication-requests) ([source](agents/off-channel-communication-requests.md)) | Weekly | Weekly agent that scans archived emails, chats, and texts for requests to move business conversations to unapproved platforms like personal text, WhatsApp, or Signal. |
| [Reg S-P text incident response](https://www.greenboard.com/agents/reg-s-p-text-incident-autopilot) ([source](agents/reg-s-p-text-incident-autopilot.md)) | On event | Event-driven agent that inspects detected client PII in text or unencrypted messaging under amended SEC Regulation S-P, starts the incident timeline, and drafts escalation and customer notice records. |
| [Unlogged customer complaints](https://www.greenboard.com/agents/unlogged-customer-complaints) ([source](agents/unlogged-customer-complaints.md)) | Daily | Daily agent that scans inbound and outbound client emails and texts for expressions of dissatisfaction that read as regulatory complaints and reconciles them against your complaint log. |
| [Watched-user flag alerts](https://www.greenboard.com/agents/watched-user-flag-alerts) ([source](agents/watched-user-flag-alerts.md)) | Real time | Real-time or high-frequency agent that monitors flagged communications for specific watched users (such as reps under heightened supervision) and prepares immediate reviewer alerts. |
| [Wire fraud signals](https://www.greenboard.com/agents/wire-fraud-signals) ([source](agents/wire-fraud-signals.md)) | Daily | Daily agent that scans inbound emails and texts for wire-instruction changes, urgent money-movement requests, and look-alike or spoofed sender domains. |

### Personal trading (12)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Brokerage connection lost alerts](https://www.greenboard.com/agents/brokerage-connection-lost-alerts) ([source](agents/brokerage-connection-lost-alerts.md)) | Daily | Daily agent that detects employee brokerage account connections that broke or stopped syncing holdings and trades, and drafts relink instructions for the employee and compliance. |
| [Exempt account tag alerts](https://www.greenboard.com/agents/exempt-account-tag-alerts) ([source](agents/exempt-account-tag-alerts.md)) | On event | Event-driven agent that flags whenever a user or admin tags a personal account as exempt from reporting, checks the stated reason against Rule 204A-1 criteria, and prepares a compliance verification check. |
| [Insider trading news check](https://www.greenboard.com/agents/insider-trading-news-check) ([source](agents/insider-trading-news-check.md)) | Weekly | Weekly agent that reviews personal trades above a dollar threshold and checks news, earnings, and SEC filings around each trade date for potential MNPI timing red flags. |
| [New hire 10-day holdings chaser](https://www.greenboard.com/agents/new-hire-10-day-holdings-chaser) ([source](agents/new-hire-10-day-holdings-chaser.md)) | Weekly | Weekly agent that tracks new access persons against the SEC Rule 204A-1 10-day deadline for Initial Holdings Reports or brokerage connections and drafts overdue alerts and reminders. |
| [Personal trade pre-clearance check](https://www.greenboard.com/agents/trade-pre-clearance) ([source](agents/trade-pre-clearance.md)) | Per request | Evaluates an employee’s personal trade pre-clearance request against your restricted list, blackout windows, holding periods, and Code of Ethics rules. |
| [Portfolio concentration across custodians](https://www.greenboard.com/agents/trade-concentration-across-venues) ([source](agents/trade-concentration-across-venues.md)) | Daily | Daily agent that combines client and firm positions held across multiple custodians and venues and checks them against issuer, sector, and account-type concentration limits. |
| [Preclearance confirmation matcher](https://www.greenboard.com/agents/preclearance-confirmation-matcher) ([source](agents/preclearance-confirmation-matcher.md)) | Daily | Daily agent that reconciles approved personal trade preclearances against executed brokerage trades to find expired/unexecuted approvals and trades executed without preclearance. |
| [Preclearances approved by email](https://www.greenboard.com/agents/preclearances-approved-by-email) ([source](agents/preclearances-approved-by-email.md)) | Daily | Daily agent that scans archived emails for personal trade approvals granted over email instead of in your preclearance system and checks whether a formal system record exists. |
| [Restricted and watch list hygiene](https://www.greenboard.com/agents/restricted-and-watch-list-hygiene) ([source](agents/restricted-and-watch-list-hygiene.md)) | Weekly | Weekly agent that audits your compliance restricted and watch lists for expired entries, missing tickers or CUSIPs, duplicate names, and stale untouched items. |
| [Statement upload chaser](https://www.greenboard.com/agents/statement-upload-chaser) ([source](agents/statement-upload-chaser.md)) | Monthly | Monthly agent that identifies manually monitored employee brokerage accounts missing this period’s statement and drafts escalating reminder tasks. |
| [Undisclosed private investments in email](https://www.greenboard.com/agents/undisclosed-private-investments-email) ([source](agents/undisclosed-private-investments-email.md)) | Daily | Daily agent that scans employee emails for subscription documents, capital calls, K-1s, and LP updates and reconciles them against disclosed private investments. |
| [Watchlist suggestions](https://www.greenboard.com/agents/watchlist-suggestions) ([source](agents/watchlist-suggestions.md)) | Weekly | Weekly agent that analyzes personal and client trading, firm research, and communications to suggest securities that compliance may want to add to the watch or restricted list. |

### Regulatory change (7)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Compliance manual to system settings sync](https://www.greenboard.com/agents/manual-to-settings-sync) ([source](agents/manual-to-settings-sync.md)) | On event | Reads your compliance manual whenever it is updated and compares stated thresholds and rules against your compliance system settings, surveillance lexicons, and trade tests. |
| [Enforcement self-check](https://www.greenboard.com/agents/enforcement-self-check) ([source](agents/enforcement-self-check.md)) | Monthly | Monthly agent that takes relevant SEC or FINRA enforcement actions and tests your own firm’s records against the same fact patterns, documenting findings or "no hits" as evidence. |
| [Policy contradiction finder](https://www.greenboard.com/agents/policy-contradiction-finder) ([source](agents/policy-contradiction-finder.md)) | Quarterly | Quarterly agent that reads across all your firm’s policies, manuals, and disclosures to surface internal contradictions (such as differing gift limits or blackout rules) with suggested fixes. |
| [Policy review reminders](https://www.greenboard.com/agents/policy-review-reminders) ([source](agents/policy-review-reminders.md)) | Monthly | Monthly agent that checks your policy register for documents not reviewed within the past 12 months and prepares targeted review tasks for policy owners. |
| [Regulatory update digest](https://www.greenboard.com/agents/policy-update-digest) ([source](agents/policy-update-digest.md)) | Weekly | Weekly agent that summarizes recent SEC, FINRA, and state regulatory updates and ranks which ones matter for your firm and why. |
| [SEC enforcement summary](https://www.greenboard.com/agents/sec-enforcement-summary) ([source](agents/sec-enforcement-summary.md)) | Monthly | Monthly agent that summarizes SEC and FINRA enforcement actions relevant to your firm’s business model and routes an executive briefing for review and filing. |
| [SEC rules vs. firm policies gap check](https://www.greenboard.com/agents/regulatory-policy-gap-check) ([source](agents/regulatory-policy-gap-check.md)) | Quarterly | Quarterly agent that compares new and amended SEC and FINRA rules against your written policies and procedures and drafts redlined updates. |

### Regulatory filings (4)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Form ADV annual amendment prep](https://www.greenboard.com/agents/form-adv-annual-amendment-prep) ([source](agents/form-adv-annual-amendment-prep.md)) | Annually | Annual agent that gathers year-end AUM, client counts, disciplinary disclosures, conflicts, and personnel changes to draft a Form ADV Part 1A, 2A, and 2B change checklist ahead of the 90-day filing deadline. |
| [Form ADV Part 2A annual delivery check](https://www.greenboard.com/agents/adv-2a-annual-delivery-email) ([source](agents/adv-2a-annual-delivery-email.md)) | Annually | Annual agent that checks archived outbound emails to verify whether Form ADV Part 2A (or a Summary of Material Changes) was delivered to every client within 120 days of fiscal year end. |
| [Form CRS update check](https://www.greenboard.com/agents/form-crs-update-check) ([source](agents/form-crs-update-check.md)) | On event | Event-driven agent that monitors changes to Form ADV, fee schedules, services, or disciplinary history to determine whether Form CRS requires an update and 60-day client delivery. |
| [Privacy notice annual delivery check](https://www.greenboard.com/agents/privacy-notice-annual-delivery-email) ([source](agents/privacy-notice-annual-delivery-email.md)) | Annually | Annual agent that checks archived outbound emails (and postal/portal logs) to verify whether the annual Regulation S-P privacy notice was delivered to every covered customer. |

### Registration (FINRA) (4)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [CRD change amendment check](https://www.greenboard.com/agents/crd-change-amendment-check) ([source](agents/crd-change-amendment-check.md)) | Daily | Daily agent that inspects changes in registered reps’ CRD records (disclosures, employment, exams, residences, registrations) and determines whether Form U4 or Form ADV Part 2B amendments are due within 30 days. |
| [Form ADV Part 2B vs. Form U4 sync check](https://www.greenboard.com/agents/adv-2b-vs-u4-sync-check) ([source](agents/adv-2b-vs-u4-sync-check.md)) | Weekly | Weekly agent that compares each supervised person’s Form ADV Part 2B brochure supplement against their latest Form U4/CRD record to catch mismatches across disciplinary history, OBAs, employment, education, and exams. |
| [Form U5 deadline watcher](https://www.greenboard.com/agents/u5-deadline-watcher) ([source](agents/u5-deadline-watcher.md)) | On event | Event-driven agent that starts the 30-day FINRA Form U5 filing clock when an employee is terminated, drafts the Form U5 and termination-reason checks, and sets milestone reminders. |
| [IAR state registration coverage](https://www.greenboard.com/agents/iar-state-registration-coverage) ([source](agents/iar-state-registration-coverage.md)) | Monthly | Monthly agent that compares the states where each advisor’s clients reside against the states where that advisor holds active IAR registrations and flags potential state licensing gaps. |

### Forms & attestations (4)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Attestation chaser](https://www.greenboard.com/agents/attestation-chaser) ([source](agents/attestation-chaser.md)) | Weekly | Weekly agent that tracks who still owes a quarterly or annual compliance attestation and drafts escalating reminders for employees and their managers ahead of the deadline. |
| [Auto-approval audit](https://www.greenboard.com/agents/auto-approval-audit) ([source](agents/auto-approval-audit.md)) | Weekly | Weekly agent that audits employee form submissions (OBAs, G&E, private investments, political contributions) that were auto-approved without human review and flags the settings that caused them. |
| [Late quarterly attestation report](https://www.greenboard.com/agents/late-quarterly-attestation-report) ([source](agents/late-quarterly-attestation-report.md)) | Quarterly | Quarterly agent that audits attestation completion after the due date (such as Jan 31, Apr 30, Jul 31, Oct 31) and generates a compliance-file report of on-time, late, and still-missing submitters. |
| [Legal disclosure 'Yes' answers](https://www.greenboard.com/agents/legal-disclosure-yes-answers) ([source](agents/legal-disclosure-yes-answers.md)) | On submission | Submission-triggered agent that flags any employee answering "Yes" to a legal, regulatory, disciplinary, complaint, lien, or bankruptcy question on an attestation and drafts follow-up and U4/ADV 2B checks. |

### Gifts & entertainment (2)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Gifts and entertainment limit tracker](https://www.greenboard.com/agents/gifts-and-entertainment-limit-tracker) ([source](agents/gifts-and-entertainment-limit-tracker.md)) | On submission + weekly | Tracks each employee’s year-to-date gifts and entertainment totals against firm and FINRA Rule 3220 limits, flags over-limit requests, and generates a weekly compliance summary. |
| [Unreported gifts in email](https://www.greenboard.com/agents/unreported-gifts-in-email) ([source](agents/unreported-gifts-in-email.md)) | Daily | Daily agent that scans archived employee emails for gifts, tickets, dinners, and hospitality and reconciles them against submitted G&E disclosures. |

### Outside activities (3)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Pay-to-Play (Rule 206(4)-5) monitor](https://www.greenboard.com/agents/pay-to-play-rule-206-4-5-monitor) ([source](agents/pay-to-play-rule-206-4-5-monitor.md)) | Weekly | Weekly agent that audits employee political contributions against SEC Rule 206(4)-5 $150 / $350 de minimis limits, election-cycle aggregation, and two-year look-back windows for covered associates. |
| [Political contribution receipts in email](https://www.greenboard.com/agents/political-contribution-receipts-email) ([source](agents/political-contribution-receipts-email.md)) | Daily | Daily agent that scans employee emails for campaign and PAC donation receipts (such as ActBlue or WinRed) and reconciles them against political contribution preclearances. |
| [Undisclosed OBAs in email](https://www.greenboard.com/agents/undisclosed-obas-email) ([source](agents/undisclosed-obas-email.md)) | Weekly | Weekly agent that scans employee emails for side businesses, board seats, LLC formations, paid speaking, or consulting and reconciles them against disclosed Outside Business Activities. |

### Vendor management (4)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [SOC 2 and vendor reassessment watcher](https://www.greenboard.com/agents/soc-2-and-vendor-reassessment-watcher) ([source](agents/soc-2-and-vendor-reassessment-watcher.md)) | Monthly | Monthly agent that audits vendor records for expiring SOC 2 or ISO 27001 reports, overdue annual reviews, and unassigned vendor owners. |
| [Vendor diligence questionnaire review](https://www.greenboard.com/agents/vendor-diligence-review) ([source](agents/vendor-diligence-review.md)) | Per vendor | Reviews a vendor’s due diligence questionnaire, SOC 2 report, and security policies against your standards and drafts follow-up questions. |
| [Vendor inventory gaps](https://www.greenboard.com/agents/vendor-inventory-gaps) ([source](agents/vendor-inventory-gaps.md)) | Quarterly | Quarterly agent that cross-checks policies, contracts, accounts payable lists, and annual reviews against your vendor inventory to surface unregistered vendors. |
| [Vendor public events report](https://www.greenboard.com/agents/vendor-public-events-report) ([source](agents/vendor-public-events-report.md)) | Weekly | Weekly agent that scans public news, regulatory actions, court filings, and breach disclosures for your firm’s critical vendors and flags risk events for review. |

### Reporting & exams (4)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Board and Compliance Committee pack](https://www.greenboard.com/agents/board-compliance-committee-pack) ([source](agents/board-compliance-committee-pack.md)) | Monthly or quarterly | Monthly or quarterly agent that rolls up compliance KPIs across surveillance, attestations, marketing, trading, complaints, and vendors into an executive committee pack. |
| [Exam request packet builder](https://www.greenboard.com/agents/exam-prep-packet) ([source](agents/exam-prep-packet.md)) | On demand | Takes an SEC or FINRA examination document request list and maps each numbered item to your supporting policies, logs, and reports, flagging gaps on day one. |
| [Policy-to-test coverage map](https://www.greenboard.com/agents/policy-to-test-coverage-map) ([source](agents/policy-to-test-coverage-map.md)) | Quarterly | Quarterly agent that maps every requirement in your compliance policies to the recurring workflow, supervisory control, or test that monitors it, highlighting untested policy promises. |
| [Pre-exam self-audit](https://www.greenboard.com/agents/pre-exam-self-audit) ([source](agents/pre-exam-self-audit.md)) | On request | On-request agent that simulates an SEC or FINRA examiner walkthrough across your exam-period logs, filings, and controls to surface findings, missing evidence, and suggested fixes before regulators arrive. |

### Client reviews (2)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Annual household review tracker](https://www.greenboard.com/agents/annual-household-review-tracker) ([source](agents/annual-household-review-tracker.md)) | Monthly | Monthly agent that tracks when each client household last completed an annual suitability/IPS review and when advisory agreements expire, alerting advisors on overdue or upcoming renewals. |
| [Client death or incapacity notices](https://www.greenboard.com/agents/client-death-or-incapacity-notices) ([source](agents/client-death-or-incapacity-notices.md)) | Daily | Daily agent that scans inbound emails and texts for notices from family members, attorneys, or executors reporting a client’s death or incapacity and drafts immediate advisor, operations, and trusted-contact follow-up steps. |

### People & access (2)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Approved designation sync](https://www.greenboard.com/agents/approved-designation-sync) ([source](agents/approved-designation-sync.md)) | Daily | Daily agent that finds newly approved professional designations and degrees (CFP, CFA, CPA, ChFC) and drafts updates for employee compliance profiles and Form ADV Part 2B. |
| [Onboarding completion alerts](https://www.greenboard.com/agents/onboarding-completion-alerts) ([source](agents/onboarding-completion-alerts.md)) | On event | Event-driven agent that monitors new employees’ compliance onboarding tasks, verifies completeness when marked done, and sends a clean sign-off alert to the compliance admin. |

### Workflows & tasks (4)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Admin workflow on-time completion report](https://www.greenboard.com/agents/admin-workflow-on-time-completion-report) ([source](agents/admin-workflow-on-time-completion-report.md)) | Quarterly | Quarterly agent that measures on-time completion rates for admin- and compliance-owned workflow tasks by assignee and lists every late or overdue item. |
| [Compliance workflow and task builder](https://www.greenboard.com/agents/compliance-workflow-task-builder) ([source](agents/compliance-workflow-task-builder.md)) | On request | On-request agent that turns a plain-language compliance policy or process description into a structured workflow with tasks, owners, cadences, guardrails, and evidence steps. |
| [Stale request cleanup](https://www.greenboard.com/agents/stale-request-cleanup) ([source](agents/stale-request-cleanup.md)) | Monthly | Monthly agent that identifies approvals, employee requests, and workflow runs left open with no activity for months and proposes close, cancel, or reassign actions. |
| [Workflows with no owner](https://www.greenboard.com/agents/workflows-with-no-owner) ([source](agents/workflows-with-no-owner.md)) | Weekly | Weekly agent that finds active compliance workflows and recurring tasks with no assignee or assigned to a deactivated/terminated user and proposes replacement owners. |

### Archive health (1)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Website archive failure alerts](https://www.greenboard.com/agents/website-archive-failure-alerts) ([source](agents/website-archive-failure-alerts.md)) | Daily | Daily agent that audits scheduled website archive captures for failed, timed-out, incomplete, or blank-page crawls and prepares a prioritized remediation and retry queue. |

### Data quality (2)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Custodial account to advisor mapping](https://www.greenboard.com/agents/custodial-account-to-advisor-mapping) ([source](agents/custodial-account-to-advisor-mapping.md)) | Daily | Daily agent that reconciles custodial rep codes on incoming accounts against your advisor directory to propose clean rep-to-account mappings and flag orphaned or split rep codes. |
| [Custodial account to household mapping](https://www.greenboard.com/agents/custodial-account-to-household-mapping) ([source](agents/custodial-account-to-household-mapping.md)) | Daily | Daily agent that compares unmapped custodial accounts against your firm’s client household directory using tax IDs, addresses, and account titles to propose clean household links. |

### Firm administration (1)

| Agent | Cadence | What it does |
| --- | --- | --- |
| [Compliance FAQ builder](https://www.greenboard.com/agents/compliance-faq-builder) ([source](agents/compliance-faq-builder.md)) | On request | On-request agent that turns recurring employee compliance questions from email or chat into clear, policy-cited FAQ entries for admin approval. |

## Repository structure

- `agents/<slug>.md` — One Markdown file per agent (YAML frontmatter + structured overview + portable prompt + FAQs)
- `scripts/validate.mjs` — Contract validator (`npm run validate`)
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — File specification and prompt rules

## License

MIT — © 2026 [Greenboard, Inc.](https://www.greenboard.com)
