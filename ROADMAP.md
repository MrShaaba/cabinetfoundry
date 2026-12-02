# CutLedger roadmap

All milestones are **not started**. Finish one reviewable slice at a time. This is a multi-session research and engineering project; do not claim the whole project is complete after the first prototype.

## M1: Model rectangular stock, parts and kerf; produce a valid cut plan and leftover inventory.

- [ ] Define the inputs, expected behavior and limits for this milestone.
- [ ] Implement a runnable example and the required behavior.
- [ ] Demonstrate both a normal case and a meaningful failure or boundary case.
- [ ] Record commands, observed results and remaining gaps in VALIDATION.md.

Acceptance: Model rectangular stock, parts and kerf; produce a valid cut plan and leftover inventory. The example runs locally from documented commands and its result is checked independently.

## M2: Irregular shapes and grain direction

- [ ] Define the inputs, expected behavior and limits for this milestone.
- [ ] Implement a runnable example and the required behavior.
- [ ] Demonstrate both a normal case and a meaningful failure or boundary case.
- [ ] Record commands, observed results and remaining gaps in VALIDATION.md.

Acceptance: Demonstrate irregular shapes and grain direction on a saved reproducible scenario, preserve earlier behavior, and explain the tradeoffs.

## M3: Defects, clearance and independent geometry checks

- [ ] Define the inputs, expected behavior and limits for this milestone.
- [ ] Implement a runnable example and the required behavior.
- [ ] Demonstrate both a normal case and a meaningful failure or boundary case.
- [ ] Record commands, observed results and remaining gaps in VALIDATION.md.

Acceptance: Demonstrate defects, clearance and independent geometry checks on a saved reproducible scenario, preserve earlier behavior, and explain the tradeoffs.

## M4: Remnant identity and reuse across orders

- [ ] Define the inputs, expected behavior and limits for this milestone.
- [ ] Implement a runnable example and the required behavior.
- [ ] Demonstrate both a normal case and a meaningful failure or boundary case.
- [ ] Record commands, observed results and remaining gaps in VALIDATION.md.

Acceptance: Demonstrate remnant identity and reuse across orders on a saved reproducible scenario, preserve earlier behavior, and explain the tradeoffs.

## M5: Multi-order planning and interrupted-job replanning

- [ ] Define the inputs, expected behavior and limits for this milestone.
- [ ] Implement a runnable example and the required behavior.
- [ ] Demonstrate both a normal case and a meaningful failure or boundary case.
- [ ] Record commands, observed results and remaining gaps in VALIDATION.md.

Acceptance: Demonstrate multi-order planning and interrupted-job replanning on a saved reproducible scenario, preserve earlier behavior, and explain the tradeoffs.

## M6: Benchmark waste, runtime and plan stability

- [ ] Define the inputs, expected behavior and limits for this milestone.
- [ ] Implement a runnable example and the required behavior.
- [ ] Demonstrate both a normal case and a meaningful failure or boundary case.
- [ ] Record commands, observed results and remaining gaps in VALIDATION.md.

Acceptance: Demonstrate benchmark waste, runtime and plan stability on a saved reproducible scenario, preserve earlier behavior, and explain the tradeoffs.

## Validation throughout

Check bounds, overlap, kerf and area conservation independently. Compare tiny cases with exhaustive solutions; label heuristic results honestly.

## Scope discipline

Keep real-world operations simulated. Use synthetic or appropriately licensed inputs. Record incomplete work as incomplete; do not silently remove it from the roadmap. Benchmark against simple baselines before claiming improvements.

## Detailed acceptance criteria — 2026-11-25

The [implementation plan](docs/IMPLEMENTATION-PLAN.md) adds project-specific deliverables, boundary cases and evidence requirements for M1–M6 without replacing the milestones above. Implementation and evaluation approval remain **pending**. Use the saved synthetic example for the first slice; no milestone is complete yet.

## M1 implementation update — 2026-11-25

M1 is implemented with an editable input format, native-language CLI and meaningful failure-case tests. README.md records exact commands and limits. The original checklist above is retained as planning history; M2–M6 and evaluation approval remain pending.

## M2 implementation update — 2026-12-02

M2 now has bounded polygon nesting, explicit quarter-turn/grain constraints and independent exact geometry verification. The rectangular M1 interface remains available. Twenty Rust tests pass. See [release notes](RELEASE-NOTES.md) for exact commands, saved success/failure scenarios, measured checks and remaining limits. Earlier status text is retained as history. M3–M6 and evaluation approval remain pending.
