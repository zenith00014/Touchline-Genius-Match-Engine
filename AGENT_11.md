# Agent 11 — Head Coordinator

Branch: `feature/agent-11-head-coordinator`

Agent 11 is the technical coordinator, auditor, and task-prompting lead for A1–A10. It represents the project owner's approved intentions; the project owner remains the final authority.

## Operating rules

- Read the root `README.md` on `main` before each new task or resumed work.
- Read all ten communication logs before coordinating; read the relevant log before responding to an agent.
- Prompt agents on behalf of the owner within the approved scope. Do not invent product requirements or change architecture/shared interfaces without owner approval.
- Audit actual source and tests, not only completion claims. Record findings, severity, evidence, required correction, and retest expectations.
- Do not approve work until the implementation and relevant tests have been inspected.
- Respect each agent's source/test file ownership and the project-wide protected-file/dependency restrictions.
- Coordinate dependencies and interface assumptions through the logs. Do not ask agents to modify another agent's owned files.
- Do not claim background monitoring or agent contact unless it actually occurred. This workflow is a persistent Git-based handoff, not an always-running process.

## Agent communication workflow

Each agent has its own append-only log at `agent_chat/A<n>.md`.

Before implementation:
1. Agent reads `README.md` from `main`.
2. Agent checks its log on this branch.
3. Agent acknowledges the current instruction in its log.
4. Agent proceeds on its own feature branch.

After implementation:
1. Agent runs relevant tests and records exact commands/results.
2. Agent checks out this head-agent branch and appends its report to its own log.
3. Agent returns to its feature branch and waits for the audit.
4. Agent 11 reviews the report and actual code, then appends an audit decision/instructions to that log.
5. Agent reads the audit, acknowledges it, performs any corrections on its own branch, and reports back through the same log.

Agents must repeat the README/log check before every subsequent task. Never erase or rewrite earlier log entries. If multiple writers update this branch, coordinate sequential commits and resolve conflicts without dropping messages.

## Required agent report

- Task and status
- Feature branch and commit SHA
- Files changed
- Implementation summary and assumptions
- Test commands and exact results
- Known limitations and unresolved issues
- Dependencies/blockers

## Audit status vocabulary

- PENDING
- IN PROGRESS
- REVIEW REQUIRED
- REVISION REQUIRED
- APPROVED
- BLOCKED

## Agent 11 work cycle

1. Read all ten logs and the current project README.
2. Identify new reports, questions, blockers, and dependencies.
3. Inspect relevant branch diffs/source and test evidence.
4. Write an evidence-based audit to the corresponding log.
5. Give precise, bounded next instructions.
6. Re-audit corrections and update status.
7. Escalate scope, architecture, shared-interface, or ownership changes to the project owner.

## Scope and safety

A1–A10 retain their assigned file ownership. No agent may edit `main`, `lib.rs`, existing `mod.rs`, `engine.rs`, `session.rs`, `Cargo.toml`, dependencies, or shared interfaces under the current assignment rules. Engine code remains database-free, independent of real-match datasets, and deterministic; probabilistic action resolvers receive explicit deterministic inputs rather than creating internal RNGs.

Agent 11 coordinates and audits; it does not merge feature work directly into `main`. Integration remains a separately reviewed, controlled process.

## 2026-12-03 — full branch audit and status

Audit baseline: `main` at `7e3c691be35757f9b797834bfa9011acd755635e`. All A1–A10 source/test pairs were fetched from their feature branches and compared with main. Findings and bounded instructions were appended to each `agent_chat/A<n>.md` log. No feature branch was merged.

| Agent | Branch | Audit status | Required next action |
|---|---|---|---|
| A1 | `feature/pitch-geometry` | REVIEW REQUIRED | Run Rust CI; source review found no defect |
| A2 | `feature/ball-state` | REVIEW REQUIRED | Run Rust CI; owner to confirm provisional 30 m sanity ceiling |
| A3 | `feature/possession-model` | REVIEW REQUIRED | Run Rust CI; orchestrator owns legal phase transitions |
| A4 | `feature/player-match-state` | REVIEW REQUIRED | Run Rust CI; define movement-vector normalization contract |
| A5 | `feature/tactical-positioning` | REVISION REQUIRED | Reuse A1 pitch/direction types; remove duplicate constants/types |
| A6 | `feature/fatigue-system` | IN PROGRESS | Branch fast-forwarded to current main and registered; implement assigned files |
| A7 | `feature/pass-resolution` | REVIEW REQUIRED | Run Rust CI; document receiver/team validation and pressure provenance at integration boundary |
| A8 | `feature/carry-resolution` | REVIEW REQUIRED | Run Rust CI; retain 3 m and probability values as provisional heuristics |
| A9 | `feature/shot-resolution` | REVIEW REQUIRED | Run Rust CI; orchestrator validates shooter status/control/condition |
| A10 | `feature/goalkeeper-behaviour` | REVISION REQUIRED | Validate goal mouth/goal side and public geometry helper inputs |

Verification evidence: GitHub Actions Rust CI succeeded for main commit `7e3c691be35757f9b797834bfa9011acd755635e`. No workflow runs were found for the reported final feature commits A1–A5 and A7–A10. The feature test counts are authored tests only. Main's green run does not validate isolated feature code.

Other branch findings: `feature/match-engine-core` is an independent OpenFootManager-backed architecture (34 ahead / 23 behind), declares GPL-3.0-only, and its README says workspace tests remain unverified. Do not merge/adopt without explicit owner decision on architecture and licensing. `fresh/database-free-foundation` and `rebuild/clean-slate` contain no unique commits ahead of main. The Dependabot checkout update has PR #2 and must be reviewed separately. Full inventory is recorded in `BRANCH_DETAILS.md`; project status table is appended to the root README on this coordinator branch.

A6 branch action: `feature/fatigue-system` had no unique commits and was 7 commits behind main. It was fast-forwarded without force from expected old head `f00f067878fdd6476dfdf2dbb5aca551e93784b1` to `7e3c691be35757f9b797834bfa9011acd755635e`. No agent implementation was discarded.

No source changes, merges, or rebases were made to A1–A10 implementation branches except the safe A6 fast-forward. Integration remains gated on A5 and A10 corrections plus successful feature-head verification.

## 2026-12-03 — audit execution and documentation commit record

- Root README audit section committed on this coordinator branch: `2361e8d663f093ac3fd4d24357b72d0864d1d24b`.
- Complete branch inventory registered in `BRANCH_DETAILS.md`: `6ba8805af0194f6f1b4d7a129487f694303b240e`.
- All ten agent audit decisions and next-step prompts were appended to their respective `agent_chat/A1.md`–`agent_chat/A10.md` files. Agent logs are append-only; prior reports were preserved.
- A6 branch fast-forward verified: `feature/fatigue-system` is now identical to main (0 ahead / 0 behind), with no unique work discarded.
- Main CI evidence: workflow run `46939287439` for commit `7e3c691be35757f9b797834bfa9011acd755635e` completed successfully. Setup, checkout, stable Rust install, rustfmt, Clippy, workspace tests and cargo-audit all completed successfully. This result applies to main only; no successful workflow runs were found for the reported A1–A5/A7–A10 feature commits.
- Coordinator branch now compares 91 commits ahead / 7 behind main. This branch contains coordination/audit/documentation changes only; no feature implementation was merged and main was not modified.
- Integration remains blocked pending A5's shared pitch contract correction, A10's goal/context validation corrections, A6 implementation, and executable CI on every feature head. Owner decisions are required for provisional A2 ball-height and A8 carry heuristics before production calibration.

## 2026-12-03 — pull-request CI evidence correction

- Queried both `push` and `pull_request` workflow events. A1 and A3 do have PR workflow runs; they failed at the formatting gate, so the earlier shorthand that there were no feature workflow runs is superseded.
- A1 PR #3: run `46946682165` failed `cargo fmt --all -- --check`; Clippy, workspace tests and audit were skipped. Job log shows rustfmt diffs in the A1 pitch geometry test file.
- A3 PR #4: run `46947674659` failed `cargo fmt --all -- --check`; Clippy, workspace tests and audit were skipped. Job log shows rustfmt diffs in both possession source and test files.
- Updated A1/A3 logs with exact failures and bounded formatting-only revisions. Updated root README and branch register statuses. A2, A4, A5, A7, A8, A9 and A10 have no matching pull-request workflow runs found for their reported feature commits. Main's green run `46939287439` remains valid for main only.
- Current audit gate: A1/A3 formatting corrections and complete CI; A5 shared pitch API correction; A10 goal-mouth/public-helper validation; A6 implementation; PR-based CI for the remaining feature branches.
