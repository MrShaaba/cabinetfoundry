# CutLedger release notes — 2026-12-02

M1 rectangular guillotine planning remains available. M2 adds a separate polygon nesting mode with an independently checked result. This is an AI-assisted personal-project build; no program eligibility or full-roadmap completion is claimed.

## Run

From this directory:

```sh
./run.sh nest examples/polygons.json /tmp/cutledger-polygons.json
./run.sh verify-nest examples/polygons.json /tmp/cutledger-polygons.json
./run.sh nest examples/grain-rejected.json
./test.sh
```

Choose a new output path for each run. The third command is expected to exit 2 without a plan because the required rotation is not permitted. The saved successful example has a 3 × 4 mm sheet, an L-shaped 6 mm² part that fits only after 90° rotation, and 6 mm² unused material. Coordinates and area totals use exact integers; `*_area_twice` represents twice the area so half-square-millimetre polygon areas remain exact.

## Contract

`nest` accepts `units: mm`, a rectangular `stock`, optional stock `grain` (`x`, `y`, or null), and parts containing `id`, `vertices`, `allowed_rotations` and optional local `grain`. Coordinates must be integers in 0..1000, sheet sides 1..1000, with 1..100 parts and 3..128 vertices each. Vertices describe a simple polygon without repeated or consecutive collinear vertices. Rotations are explicit quarter turns; grain may reverse sign but must remain on the declared stock axis. A part with grain requires known stock grain.

The search is deterministic and conservative: it places non-overlapping bounding boxes in input order at existing right/bottom edges. It can reject feasible concave interlocks. That diagnostic is not an infeasibility certificate. Verification is separate: ear clipping plus exact separating-axis triangle checks detect intersecting polygon interiors, including containment. Touching boundaries are permitted. Tests include a valid concave interlock that the conservative planner misses, proving that the checker does not merely repeat the search's bounding-box rule.

## Validation and limits

Executed `./test.sh`: 20 Rust integration tests pass (12 retained rectangular checks and eight polygon checks), including invalid/self-intersecting polygons, grain, permitted rotation, tampered coordinates/areas, extreme integers, overlap, reverse winding, concave interlocks, no-overwrite and failed-request output behaviour. The CLI demo and saved-plan verification passed.

Polygon mode is a zero-clearance **nesting** plan, not a machine-ready cut sequence. It has no polygon kerf offset, defect masks, free-form remnant geometry or persistent inventory. `unused_area_twice` is an accounting remainder, not identified reusable inventory. Use the original `plan` command for rectangular guillotine cuts with kerf. M3–M6 remain unimplemented. No global optimality, manufacturing safety or production readiness is asserted.
