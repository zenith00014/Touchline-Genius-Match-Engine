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
