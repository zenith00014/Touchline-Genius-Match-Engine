# Source adoption and licensing

The authoritative simulator is OpenFootManager's live-match engine from [openfootmanager/openfootmanager](https://github.com/openfootmanager/openfootmanager), pinned to commit `e128a84b058700b358404526cac176d15778f222`.

The upstream engine crate lives inside a larger repository at `src-tauri/crates/engine`; that repository has no root Cargo manifest, so Cargo cannot consume the nested package as a direct Git dependency. To keep the integration buildable and reproducible, the complete engine crate source snapshot is vendored under `vendor/ofm-engine`. The upstream source files retain their module structure. The local manifest removes only the original workspace-lint inheritance and pins the direct dependencies needed by this workspace.

OpenFootManager is distributed under GNU GPL version 3. This project therefore uses GPL-3.0-only for the combined work. The upstream license text is retained in the root `LICENSE.md`; provenance and the exact upstream commit are recorded in `vendor/ofm-engine/UPSTREAM.md`.

## Integration boundary

- OFM decides all football outcomes. The adapter translates OFM events into Touchline's versioned canonical event/replay schema.
- No other simulator source is merged into the authoritative engine.
- Pitch coordinates derived from OFM's five zones are coarse placeholders, not player tracking.
- When updating the vendored engine, copy the complete crate from a specific upstream commit, preserve notices, review upstream changes, and update the engine identity/version and tests together.
