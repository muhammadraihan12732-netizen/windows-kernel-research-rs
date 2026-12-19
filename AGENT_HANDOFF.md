# AI Agent Handoff — Read Before Editing

## User requirement

Upgrade the existing approximately 5 MB Windows Kernel Research & Forensics Lab ZIP.
**Do not remove existing files.** Add updated files, documentation, tests, and improvements
alongside the current implementation. The user intends to continue development with an AI agent.

## Non-negotiable preservation rules

- Treat the supplied repository as the source of truth.
- Preserve every original path and file unless the user later authorizes a deletion.
- Do not replace the original `README.md`; use `README_UPDATED.md` as the newer handoff entry point.
- Keep existing sample JSON, reports, scripts, Cargo manifests, lockfile, and CI workflow.
- Before editing, create a manifest of paths and SHA-256 hashes. After editing, verify that every
  original file still exists and unchanged originals have matching hashes.
- Do not include secrets, private memory dumps, or real user evidence in commits or generated reports.

## First actions

1. Inspect `Cargo.toml`, every crate manifest, all `src/` files, integration tests, scripts, and CI.
2. Produce a module-by-module capability matrix:
   - implemented and tested
   - implemented but untested
   - stub/mock/simulation only
   - documented but not implemented
3. Check whether every crate under `crates/` is registered in the workspace. Do not add a crate
   merely because its directory exists; inspect its manifest and dependencies first.
4. Run and record:
   - `rustc --version`
   - `cargo --version`
   - `cargo metadata --no-deps --format-version 1`
   - `cargo fmt --all -- --check`
   - `cargo check --workspace`
   - `cargo test --workspace`
   - `cargo clippy --workspace --all-targets -- -D warnings`
5. If a command fails, report the exact failure and fix the root cause. Do not hide failures.

## Priority engineering work

### P0 — Correctness and reproducibility
- Resolve workspace membership inconsistencies only after checking all crate manifests.
- Ensure CI runs on a supported Windows runner and, where compatible, a Linux runner for
  portable crates.
- Pin action versions responsibly and use least-privilege workflow permissions.
- Ensure demo output directories exist or are created safely.
- Make tests deterministic and independent of host-specific driver inventory.

### P1 — Code quality
- Add structured error types and actionable error messages.
- Validate JSON schema/required fields and reject malformed or oversized input safely.
- Avoid panics on untrusted evidence; use fallible parsing and bounds checks.
- Add unit tests for malformed, empty, duplicate, boundary, and unsupported input.
- Keep path handling platform-aware and avoid trusting arbitrary paths from evidence.
- Add structured logging only where it materially helps; avoid logging sensitive evidence.

### P2 — Forensic integrity
- Treat source evidence as immutable.
- Record SHA-256 hashes for imported evidence and generated reports where appropriate.
- Include tool version, schema version, analysis timestamp, and input hash in reports.
- Clearly distinguish observation, heuristic, severity, confidence, and analyst interpretation.
- Never label a heuristic as a confirmed vulnerability or compromise without corroboration.

### P3 — Windows-specific research
- Separate portable user-mode analysis from Windows-only collection.
- Prefer documented Windows APIs and Microsoft-supported driver interfaces.
- For driver signing, distinguish catalog/embedded signature presence from trust-chain validation.
- Do not implement stealth, rootkit behavior, arbitrary kernel memory writes, exploit primitives,
  persistence, or bypasses of Windows security controls.
- Any real driver prototype must be separately scoped, code-reviewed, signed appropriately for
  the lab, and tested only in a disposable VM with recovery snapshots.

## Deliverables expected from the next agent

- Updated source code with all original files preserved.
- `README_UPDATED.md` kept current.
- `docs/UPGRADE_ROADMAP.md` updated as work progresses.
- `docs/VALIDATION_REPORT_TEMPLATE.md` filled with actual results.
- New regression tests for each bug fixed.
- `CHANGELOG_ADDITIVE.md` describing additions and compatibility notes.
- A ZIP containing the full original repository plus additions, not a replacement subset.

## Completion criteria

The upgrade is complete only when:
- Original file preservation has been verified.
- Workspace metadata resolves.
- Formatting, check, tests, and Clippy results are recorded accurately.
- Documentation matches actual implementation.
- The ZIP contains both original and added files.
