# Branch details

This file is the source of truth for tracking branches created for project work. Existing unregistered branches were inventoried by Agent 11 on 2026-12-03. Creation dates that were not recoverable from the logs are marked **Not recorded** rather than guessed.

## Mandatory process

1. Create an approved work branch only when explicitly requested.
2. Create it from the latest `main` commit. Record that exact base commit SHA below.
3. Add the branch entry immediately after creation, before implementation work begins.
4. Whenever the branch is synchronized with a newer `main`, update the **Latest main sync** SHA and date.
5. When work is complete, record the pull request or merge commit and mark the branch as merged or closed.
6. Keep this file current whenever a branch is created, updated, merged, or closed.

Branch names must be descriptive and use a consistent prefix such as `feature/`, `fix/`, or `chore/`. The `main` branch remains the integration branch. Do not create branches unless the project owner explicitly asks for them.

## Branch register — audited 2026-12-03

Baseline `main`: `7e3c691be35757f9b797834bfa9011acd755635e`.

| Branch | Purpose | Created (UTC) | Base / merge-base commit | Latest main sync (UTC / commit) | Status | PR / merge commit / notes |
|---|---|---|---|---|---|---|
| `feature/agent-11-head-coordinator` | A11 instructions and append-only A1–A10 audit logs | 2026-12-02 | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | 2026-12-02 / `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Active; coordinator documentation; 7 behind main | Coordinator documentation only; no merge |
| `feature/pitch-geometry` | A1 pitch geometry | Not recorded | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Not synced after base | Revision required; 12 ahead / 7 behind | PR #3; CI run 46946682165 failed rustfmt |
| `feature/ball-state` | A2 validated 3D ball snapshot | 2026-12-03 | `4873bae07666e355577b4a49dc947c8934bc5cc1` | 2026-12-03 / `4873bae07666e355577b4a49dc947c8934bc5cc1` | Review required; 5 ahead / 4 behind | No PR located; 32 authored tests |
| `feature/possession-model` | A3 possession state/history | Not recorded | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Not synced after base | Revision required; 21 ahead / 7 behind | PR #4; CI run 46947674659 failed rustfmt |
| `feature/player-match-state` | A4 per-player match runtime state | Not recorded | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Not synced after base | Review required; 21 ahead / 7 behind | No PR located; 25 authored tests |
| `feature/tactical-positioning` | A5 formation/tactical target positions | Not recorded | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Not synced after base | Revision required; 12 ahead / 7 behind | Duplicate A1 pitch/direction API must be resolved |
| `feature/fatigue-system` | A6 fatigue/stamina | 2026-12-03 | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | 2026-12-03 / `7e3c691be35757f9b797834bfa9011acd755635e` | Active; implementation pending | Safely fast-forwarded to latest main; no unique work discarded |
| `feature/pass-resolution` | A7 pass resolution | Not recorded | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Not synced after base | Review required; 5 ahead / 7 behind | No PR located; 14 authored tests |
| `feature/carry-resolution` | A8 carrying/dribbling resolution | Not recorded | `4873bae07666e355577b4a49dc947c8934bc5cc1` | 2026-12-03 / `4873bae07666e355577b4a49dc947c8934bc5cc1` | Review required; 14 ahead / 4 behind | No PR located; 25 authored tests |
| `feature/shot-resolution` | A9 shot resolution | Not recorded | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Not synced after base | Review required; 5 ahead / 7 behind | No PR located; 17 authored tests |
| `feature/goalkeeper-behaviour` | A10 goalkeeper response | Not recorded | `f00f067878fdd6476dfdf2dbb5aca551e93784b1` | Not synced after base | Revision required; 5 ahead / 7 behind | No PR located; 11 authored tests |
| `feature/match-engine-core` | Alternative OpenFootManager-backed engine/adapter | Not recorded | `9a4a09b4f76d35ad8149fad67d5a549df100f1dd` | Not synced after base | Separate architecture; 34 ahead / 23 behind | PR #1; GPL-3.0-only decision and unverified workspace |
| `fresh/database-free-foundation` | Earlier foundation branch | Not recorded | `6de62370b2418e5a3cc6230d82b08bcc39047b7e` | Not synced after base | Stale; 0 ahead / 15 behind | No unique commits against main |
| `rebuild/clean-slate` | Earlier clean-slate rebuild branch | Not recorded | `d5eaada78175f8ab6f9e7239bcb3f36d99090831` | Not synced after base | Stale; 0 ahead / 19 behind | No unique commits against main |
| `dependabot/github_actions/actions/checkout-7` | Dependabot checkout action update | Not recorded | `99153dbbc7513f68370d43858c085d574aef4fb0` | Not synced after base | Dependency update; 1 ahead / 11 behind | PR #2; review CI/security compatibility |

## Entry template

Copy this row for each new branch and replace every placeholder:

| `feature/example-name` | Short description of the work | YYYY-MM-DD | `<base-main-sha>` | YYYY-MM-DD / `<latest-main-sha>` | Active | PR link or merge commit when complete |
