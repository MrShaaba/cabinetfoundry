# CutLedger implementation plan

Prepared 2026-11-25. Implementation: **pending**. Application validation: **pending**. Evaluation approval: **pending**. These are proposed designs and acceptance targets, not measured results.

## Design

Separate integer-millimetre geometry, a deterministic guillotine planner, a placement verifier, and an append-only offcut inventory. Start with a CLI and JSON files. Keep planner choices separate from the verifier; a valid heuristic plan is not an optimality certificate.

Primary language: Rust. Implement the domain logic independently. Record dependency names, versions and licences when selected; no dependencies have been installed.

## Small first working slice

One 1000 by 600 mm sheet, two 400 by 200 mm parts, fixed orientation and 3 mm kerf. Emit placements, cut sequence, saw waste and identified leftovers as JSON. Use full-span guillotine cuts with no trim allowance; reject an oversized part without consuming inventory.

[synthetic-example.json](synthetic-example.json) is a hand-authored fictional input specification, not an implemented API contract or a passing test. Use only synthetic data for this portfolio preparation. Keep any generator truth separate from estimator inputs.

## Six milestone deliverables

These details supplement the six milestones in [ROADMAP.md](../ROADMAP.md). All six remain pending; the original roadmap is retained.

### M1: Model rectangular stock, parts and kerf; produce a valid cut plan and leftover inventory.

Build: Implement typed stock, part, cut and offcut records; use a deterministic strip-first baseline.

Validation criteria: Verify disjoint placements and exact integer area accounting: stock = parts + kerf regions + leftovers. Reject negative dimensions and an impossible request. A checker must detect a deliberately overlapping plan.

Evidence required: saved synthetic inputs, exact run command, expected and actual results, and limitations. Status: **pending**.

### M2: Irregular shapes and grain direction

Build: Extend geometry to simple polygons and explicit allowed rotations, including grain constraints.

Validation criteria: An L-shaped fixture fits only under permitted rotations; reject self-intersections. Validate containment and intersections independently of the search algorithm.

Evidence required: saved synthetic inputs, exact run command, expected and actual results, and limitations. Status: **pending**.

### M3: Defects, clearance and independent geometry checks

Build: Add defect masks and minimum clearance to candidate placement generation.

Validation criteria: A hole crossing a proposed part is rejected; touching versus clearance boundaries have explicit cases. Verify that defects are excluded from usable offcuts without double-counting area.

Evidence required: saved synthetic inputs, exact run command, expected and actual results, and limitations. Status: **pending**.

### M4: Remnant identity and reuse across orders

Build: Persist offcut identity, parent cuts, reservations and consumption across orders.

Validation criteria: Reuse one offcut in a second order; restart and replay the inventory. Reserving the same piece twice must fail and cancelled reservations must release it exactly once.

Evidence required: saved synthetic inputs, exact run command, expected and actual results, and limitations. Status: **pending**.

### M5: Multi-order planning and interrupted-job replanning

Build: Plan multiple orders against shared inventory and preserve completed cuts during replanning.

Validation criteria: Interrupt after a saved cut and change demand. Already cut parts remain fixed; no remnant is allocated twice. Compare against independent order-by-order planning.

Evidence required: saved synthetic inputs, exact run command, expected and actual results, and limitations. Status: **pending**.

### M6: Benchmark waste, runtime and plan stability

Build: Build seeded shape families and compare the baseline with improved search.

Validation criteria: Report waste, wall time and changed placements on held-out cases. Exhaustively enumerate tiny discretized cases for a reference optimum; report gaps and timeouts without implying continuous global optimality.

Evidence required: saved synthetic inputs, exact run command, expected and actual results, and limitations. Status: **pending**.

## Build status — 2026-11-25

The proposal above is retained as design history. M1 now has a native-language implementation; see the latest [README](../README.md) and [validation notes](../VALIDATION.md) for executed checks, commands and bounded capabilities. M2–M6 and evaluation approval remain pending.

## M2 implementation update — 2026-12-02

M2 now has bounded polygon nesting, explicit quarter-turn/grain constraints and independent exact geometry verification. The rectangular M1 interface remains available. Twenty Rust tests pass. See [release notes](../RELEASE-NOTES.md) for exact commands, saved success/failure scenarios, measured checks and remaining limits. Earlier status text is retained as history. M3–M6 and evaluation approval remain pending.
