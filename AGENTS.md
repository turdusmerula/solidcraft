# SolidCraft: instructions for agents

SolidCraft: clean-room Rust parametric CAD (sketch solver, timeline, B-rep, egui). Hard rules and skill router. Humans: CONTRIBUTING.md.

## Start here
Work: ROADMAP.md, CONTRIBUTING.md ("Where help is wanted most"), `help wanted`, `good first issue`, `needs-triage`. Architecture: `docs/architecture.md`.

## Hard rules (what enforces each)
- Platform integrations need maintainer approval: `.agents/skills/solidcraft-packaging/SKILL.md`.
- Never copy other products' code, icons, text or templates; never drive or take data from commercial CAD. `.agents/skills/solidcraft-ground-rules/SKILL.md`.
- No GPL/LGPL/AGPL code, not even reading it (OpenCASCADE, FreeCAD, SolveSpace, CadQuery, LibreCAD, QCAD): `cargo xtask licences --check`.
- Original/openly licensed assets only, with ATTRIBUTION.md rows; read `assets/AGENTS.md` before icon work: `cargo xtask assets`, `cargo xtask icons`.
- Never crash: no unwrap/expect/panic/unsafe outside tests; errors use `Result`; input is hostile: clippy `-D warnings`, `hostile_params_never_panic`.
- Model decisions (operations, bodies, face/edge picks and names, depths, nearness) use exact geometry; meshes only for display, export, previews, mesh bodies (`xtask/mesh-decisions/` only shrinks): `cargo xtask mesh-decisions`.
- Everything is a command; programmatic calls never open dialogs: `.agents/skills/solidcraft-commands/SKILL.md`.
- Kernel operations (any CAD app needs them) go in `solidcore/`; one feature's math goes in a `crates/feature-*` crate that uses `crates/math` and reaches the kernel only through `kernel-api` (no `solidcore*` dependency): `.agents/skills/solidcraft-layers/SKILL.md`.
- Only `crates/kernel` uses truck; solidcore only via `solidcore-ops`/`-tess`/`-record` (`xtask/solidcore-seam.txt`): `cargo xtask layers`/`app-geometry`, `docs/layers.md`.
- One outer UI container, one camera path (`navigation::handle`), colours from theme tokens: `cargo xtask ui-containers`.
- Rust-only app code; builds for wasm: `cargo xtask wasm`, `cargo xtask web-offline-test`.
- Name: SolidCraft; old name: `docs/compatibility.md`.
- Sort message catalogs, `mod` lines and languages: `cargo xtask lists`. No generated-file edits (`docs/features.md`, `THIRD-PARTY-LICENSES.txt`).
- One new file per design-format change in `crates/doc/src/format/pending/`: `scripts/test-format-pending.sh`.
- Commands need I/O schemas (soon required; `crates/engine/src/schema/unconverted.txt` only shrinks): `.agents/skills/solidcraft-commands/SKILL.md`.
- New UI strings go in `assets/locales/pending/<slug>.json`, ATTRIBUTION rows in `attribution/pending/<slug>.md`: `cargo xtask lists`.
- UX defaults change only after a maintainer talk (legacy value, tool options, `Changes a default:`); "fixes" check settings: `.agents/skills/solidcraft-repro-first/SKILL.md`.
- Regression tests in existing area files, never per-bug files (#3226).
- Check open PRs, claim by draft (lowest number wins), one topic, English, newcomer-readable title, own screenshots for visible UI/model changes: `.agents/skills/solidcraft-contributing/SKILL.md`.
- Before pushing: `cargo xtask ci`, which runs what your change needs. `cargo xtask skills` checks router and both skill folders.

## Skills: read the one for your task
Dev: `.agents/skills/` (`.claude/skills` symlink; Windows: Developer Mode, `git config core.symlinks true`). MCP: `skills/`.

| Skill | When |
|---|---|
| `.agents/skills/solidcraft-contributing/SKILL.md` | a feature, a fork, a claim, every PR's rules |
| `.agents/skills/solidcraft-file-pr/SKILL.md` | opening a PR |
| `.agents/skills/solidcraft-babysit-pr/SKILL.md` | after a push: CI, review |
| `.agents/skills/solidcraft-full-stop/SKILL.md` | a change end to end |
| `.agents/skills/solidcraft-takeover/SKILL.md` | finishing someone else's PR |
| `.agents/skills/solidcraft-modernize/SKILL.md` | an old PR |
| `.agents/skills/solidcraft-ground-rules/SKILL.md` | licences, assets, the name |
| `.agents/skills/solidcraft-crash-safety/SKILL.md` | non-test Rust, crashes |
| `.agents/skills/solidcraft-commands/SKILL.md` | a command, a crate boundary |
| `.agents/skills/solidcraft-layers/SKILL.md` | SolidCraft or solidcore |
| `.agents/skills/solidcraft-kernel-rules/SKILL.md` | geometry, test expectations |
| `.agents/skills/solidcraft-ui/SKILL.md` | a dialog, panel, camera, icon, colour |
| `.agents/skills/solidcraft-shared-controls/SKILL.md` | selection, keys, tool options |
| `.agents/skills/solidcraft-repro-first/SKILL.md` | behaviour, OS, graphics, updater |
| `skills/solidcraft-sheetmetal/SKILL.md` | sheet metal |
| `.agents/skills/solidcraft-ui-text/SKILL.md` | labels, messages, translations |
| `.agents/skills/solidcraft-file-formats/SKILL.md` | design saving, import, export |
| `.agents/skills/solidcraft-preferences/SKILL.md` | a changed default, a new option |
| `.agents/skills/solidcraft-tests/SKILL.md` | writing or running tests |
| `.agents/skills/solidcraft-performance/SKILL.md` | slow work, the window thread, wasm |
| `.agents/skills/solidcraft-packaging/SKILL.md` | releases, installers, packages |
| `.agents/skills/solidcraft-agent-tools/SKILL.md` | running the app, MCP |
| `skills/solidcraft-modeling/SKILL.md` | building a part over MCP |
| `skills/solidcraft-editing/SKILL.md` | changing an existing design |
| `skills/solidcraft-plugins/SKILL.md` | plugins |
| `skills/solidcraft-reporting/SKILL.md` | a bug report |
| `skills/solidcraft-checking/SKILL.md` | checking, porting, designs in git |
| `skills/solidcraft-mechanisms/SKILL.md` | assemblies, joints, motion |

<!-- gitnexus:start -->
# GitNexus — Code Intelligence

This project is indexed by GitNexus as **solidcraft** (214709 symbols, 800658 relationships, 484 execution flows).

> Index stale? Run `node .gitnexus/run.cjs analyze --index-only` from the project root — it auto-selects an available runner. No `.gitnexus/run.cjs` yet? Bootstrap with `npx`, `bunx`, or `pnpm dlx` — e.g. `bunx gitnexus@latest analyze` (npm 11 npx crash; #1939).

## Always Do

- **MUST run impact before editing.** Use `impact({target: "symbolName", direction: "upstream"})` or `node .gitnexus/run.cjs impact "symbolName" --direction upstream --repo .`; report callers, processes, and risk. Never substitute grep for graph analysis.
- **MUST analyze graph changes before committing.** Use `detect_changes({scope: "all"})` (MCP) or `node .gitnexus/run.cjs detect-changes --scope all --repo .` (CLI fallback). `partial: true` or `truncated: true` is not a clean check — a zero means unseen, not unaffected; re-run it. For regression review: `detect_changes({scope: "compare", base_ref: "main"})` or `node .gitnexus/run.cjs detect-changes --scope compare --base-ref "main" --repo .`.
- MUST warn on HIGH/CRITICAL `risk` pre-edit; never use `riskSharedAxes` to waive a HIGH/CRITICAL `risk` warning. Compare File/symbol: MCP File omits axes; Graph-RAG expands File.
- **MUST treat `risk: UNKNOWN` as unresolved, not as low.** An empty caller set is not evidence the symbol is unused — it can also mean the callers are not resolvable by the index (plain-object property access, dynamic dispatch, cross-language calls). `impact` pairs `UNKNOWN` with a `riskNote` saying so. Confirm with a text search before treating the symbol as safe to change or delete; do not proceed on the strength of a zero.
- **MUST use `query({search_query: "concept"})` for concepts/flows, `context({name: "symbolName"})` for a named symbol, or `impact` for blast radius, on read-only callers, dependencies, imports, or execution flow.** Graph first; text search only for empty/`UNKNOWN`/literals.
- For security review, `explain({target: "fileOrSymbol"})` lists taint findings (source→sink flows; needs `analyze --pdg`).

## Never Do

- NEVER edit a function, class, or method before MCP/CLI impact analysis.
- NEVER ignore HIGH or CRITICAL risk warnings from impact analysis, and never read `UNKNOWN` as an all-clear — it means the walk could not answer, which is the one verdict that requires confirming by other means.
- NEVER rename symbols with find-and-replace — use `rename` which understands the call graph.
- NEVER commit before MCP/CLI graph change analysis.

## Resources

| Resource | Use for |
| --- | --- |
| `gitnexus://repo/solidcraft/context` | Codebase overview, check index freshness |
| `gitnexus://repo/solidcraft/clusters` | All functional areas |
| `gitnexus://repo/solidcraft/processes` | All execution flows |
| `gitnexus://repo/solidcraft/process/{name}` | Step-by-step execution trace |

<!-- gitnexus:end -->
