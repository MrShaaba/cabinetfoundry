# CutLedger

Plan sheet cutting while tracking reusable offcuts.

Primary language: **Rust**. Status: planning scaffold; implementation has not started.

## Start here

Read [ROADMAP.md](ROADMAP.md). Source belongs in src/, checks in tests/, and design notes in docs/. No framework or dependencies have been installed.

## First working slice

Model rectangular stock, parts and kerf; produce a valid cut plan and leftover inventory.

## Difficult engineering work

- Irregular shapes and grain direction
- Defects, clearance and independent geometry checks
- Remnant identity and reuse across orders
- Multi-order planning and interrupted-job replanning
- Benchmark waste, runtime and plan stability

## Evidence and evaluation

Check bounds, overlap, kerf and area conservation independently. Compare tiny cases with exhaustive solutions; label heuristic results honestly.

This is a proposed independent project intended for several development sessions. The concept is not a claim of global uniqueness or evaluator approval. Write the implementation from scratch; record licenses and provenance for dependencies and any external data.

## Review description

Build a working prototype that demonstrates the first milestone, then extend it along the roadmap. Judge completion by the milestone acceptance checks, reproducible examples, and documented limitations.

## Preparation update — 2026-11-25

Implementation: **pending**. Evaluation approval: **pending**. See the [implementation plan](docs/IMPLEMENTATION-PLAN.md) for a bounded first slice, six concrete milestone deliverables and validation criteria. The accompanying [example](docs/synthetic-example.json) is entirely synthetic. No application code or application tests have been run.

## Runnable M1 — 2026-11-25

This update supersedes the earlier planning-only status for M1. A Rust CLI now makes deterministic rectangular guillotine cutting plans and verifies saved plans independently. M2–M6 and evaluation approval remain pending.

```sh
./run.sh plan docs/synthetic-example.json plan.json
./run.sh verify docs/synthetic-example.json plan.json
./test.sh
```

Run from this folder. The scripts use the ignored local portfolio toolchains when present; otherwise Rust/Cargo must be on PATH. Output paths must be new. Omit the final plan output path to print JSON; change the filename for another saved run.

Edit the supplied JSON: one stock sheet, unique stock/part IDs (1–64 ASCII letters, digits, underscores or hyphens; colon is reserved for generated regions), positive integer dimensions up to 1,000,000 mm, non-negative kerf, `units: mm` and `rotation: false`. The planner places parts in input order using the first suitable free rectangle, cutting a full-width strip then separating the part. No stock file is modified. An unplaceable request fails before writing a plan, even if some placements had been found. An unsuccessful heuristic search is not a proof that no other cutting arrangement exists.

The report contains part coordinates, ordered cuts, named offcuts and exact area totals. The independent checker replays the cut tree, checks requested dimensions, stock boundaries, non-overlap and area conservation. For the saved example: stock 600000 mm² = parts 160000 + kerf 7200 + offcuts 432800. The twelve Rust tests include reserved/boundary IDs, malformed plan dimensions, invalid dimensions, duplicate IDs, impossible requests, missing cuts, forged cut parents, deliberate overlap, exact fits, zero kerf and 625 generated single-part partitions.

Limits: rectangular fixed-orientation parts on one sheet, integer dimensions, no material defects, grain constraints, optimality claim or persistent inventory reservations. Exported offcut IDs prepare for later inventory work; cross-order reuse is M4. Runtime dependencies are serde and serde_json, pinned in Cargo.lock; no external geometry solver is used.

Suggested next prompt: “Add a simple SVG cut-plan view using the verified plan output.”

## M2 implementation update — 2026-12-02

M2 now has bounded polygon nesting, explicit quarter-turn/grain constraints and independent exact geometry verification. The rectangular M1 interface remains available. Twenty Rust tests pass. See [release notes](RELEASE-NOTES.md) for exact commands, saved success/failure scenarios, measured checks and remaining limits. Earlier status text is retained as history. M3–M6 and evaluation approval remain pending.
