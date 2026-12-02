# CabinetFoundry validation — 2026-12-02

Observed locally on this Mac:

- `npm test`: 9 tests passed. Covers BOM, whole-board cost, finite stock, grain-constrained orientation, thickness matching, shortages, malformed dimensions, zero kerf and 80 deterministic generated cases checked by an independent rectangle/area oracle.
- `CHROME_PATH="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" npm run test:browser`: 9 browser scenarios passed. Native calculation and WebGL rendering, assembly animation, explicit text dimensions, shortages, plan save/import, PDF import/navigation, mobile width and invalid-import rollback. No page errors.
- Uploaded the user-provided BRIMNES manual from the original project's samples: 28 pages loaded locally and page navigation worked. Its drawings were treated as references; this does not establish cut dimensions or reconstruct that product. The third-party manual is not copied into this fork.
- Visually reviewed the desktop assembly and mobile assembly. A long reference filename no longer overflows the mobile layout.
- Review corrected close-packed shelf overlap, unsupported imported select values, SVG hatch IDs for named material, and horizontal-panel grain appearance.

Screenshots, downloaded plans, logs and server PID are under ignored `.artifacts/`. Browser tests use an original synthetic PDF for repeatability without third-party assets. No real cutting, structural validation, production deployment or evaluator approval was performed.
