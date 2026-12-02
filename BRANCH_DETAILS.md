# Branch details

This file is the source of truth for tracking branches created for project work.

## Mandatory process

1. Create an approved work branch only when explicitly requested.
2. Create it from the latest `main` commit. Record that exact base commit SHA below.
3. Add the branch entry immediately after creation, before implementation work begins.
4. Whenever the branch is synchronized with a newer `main`, update the **Latest main sync** SHA and date.
5. When work is complete, record the pull request or merge commit and mark the branch as merged or closed.
6. Keep this file current whenever a branch is created, updated, merged, or closed.

Branch names must be descriptive and use a consistent prefix such as `feature/`, `fix/`, or `chore/`. The `main` branch remains the integration branch. Do not create branches unless the project owner explicitly asks for them.

## Branch register

The Agent 11 coordinator branch is registered below. The ten developer feature branches should be registered by the coordinator as they are created from the approved baseline.

| Branch | Purpose | Created (UTC) | Base main commit | Latest main sync (UTC / commit) | Status | PR / merge commit / notes |
|---|---|---|---|---|---|---|
| `feature/agent-11-head-coordinator` | Agent 11 coordination instructions and ten append-only agent communication logs | 2026-12-02 | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | 2026-12-02 / `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Active | Head-agent branch; `AGENT_11.md`, `agent_chat/A1.md`–`agent_chat/A10.md` |
| `feature/ball-state` | A2 ball position, height, velocity, movement state, last touch, validation | 2026-12-03 | `4873bae07666e355577b4a49dc947c8934bc5cc1` | 2026-12-03 / `4873bae07666e355577b4a49dc947c8934bc5cc1` | Active | Created during A11 audit; implementation not started |

## Entry template

Copy this row for each new branch and replace every placeholder:

| `feature/example-name` | Short description of the work | YYYY-MM-DD | `<base-main-sha>` | YYYY-MM-DD / `<latest-main-sha>` | Active | PR link or merge commit when complete |
