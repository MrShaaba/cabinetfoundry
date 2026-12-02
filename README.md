# CabinetFoundry

A local woodworking workbench forked from CutLedger. Bring a reference image, assembly manual or text description; confirm a rectangular cabinet's dimensions; explore its assembly, material allocation, cut layout and reusable offcuts.

The original `../cutledger` remains unchanged. Its Rust engine and tests are retained here as reference; the new browser workbench uses `web/engine.mjs`. The copied README is in [docs/CUTLEDGER-REFERENCE-README.md](docs/CUTLEDGER-REFERENCE-README.md), and source-copy hashes are in `REFERENCE-ORIGIN.json`.

## Run

Use Node.js 22 or later:

```sh
npm ci
npm start
```

Open **http://localhost:4320**. `PORT=4322 npm start` selects another port. The server binds only to loopback. Installation downloads packages; ordinary use keeps reference files and computations in the browser. There is no hosted inference service, telemetry or AWS connection.

## Workshop flow

1. Drop a PNG, JPG, WebP, PDF or plain-text reference, up to 15 MB. PDF pages can be browsed, and text from up to 50 pages is extracted locally. Photographs and scanned drawings are visual references, not automatic dimension measurements.
2. Enter text such as `Width 70 cm, height 180 cm, depth 35 cm`, or `W x H x D: 70 x 180 x 35 cm`, then choose **Read dimensions from text**. Confirm the fields before calculating. Missing dimensions keep the existing field values; conflicting labelled dimensions are rejected.
3. Set cabinet dimensions, panel/back thickness, shelves and optional doors. Describe available material one size per line:

   ```text
   Birch ply: 2 x 2440 x 1220 x 18 mm @ 65
   Back panel: 1 x 2440 x 1220 x 6 mm @ 25 grain=none
   ```

4. Set saw kerf, currency and the minimum reusable offcut edge. Calculate to update the 3D assembly, sheet layouts, costs and parts list. Drag to orbit, zoom or run the assembly animation.
5. Save/open the input plan as JSON; download cutting layouts as SVG and parts/offcuts as CSV. Draft inputs also persist locally in this browser. Uploaded reference files are not included in saved plans.

## Calculation contract

Dimensions are converted to millimetres. The current model has straight rectangular panels, butt joints and an overlay back. Cabinet depth includes the back, excludes front doors. Top, bottom and shelves fit between the sides. Doors use 2 mm exterior and centre gaps. Shelves receive equal clear spacing.

Stock quantity is finite; thickness must match. Grain follows each panel's length: vertical on sides/back/doors and across the width on horizontal panels. The planner tries deterministic guillotine placements, favouring already opened sheets, then price and remaining area. It is a feasible allocation heuristic, not proof of optimal yield or cost.

Used stock area = placed parts + saw kerf + leftover area. Material cost charges each used whole board once. Unused boards and their value are reported separately. Missing stock produces a visible incomplete estimate; the displayed price then covers only allocated boards. Reusable leftovers require both edges to meet the chosen threshold. Small strips remain accounted for but are not counted as reusable.

This release estimates rectangular cabinet designs. It does not reconstruct arbitrary furniture from images, interpret exploded drawings as a BOM, OCR scanned manuals, design joints/fixings, verify strength, model drawers, nest curved shapes or reserve inventory across jobs. Labour, hardware, tax, finish, defects and edge banding are excluded. Confirm the fabrication design before cutting.

## Verification

```sh
npm test
npx playwright install chromium
npm run test:browser
```

To use an installed browser instead: `CHROME_PATH=/path/to/chrome npm run test:browser`. The browser suite expects the local server at port 4320. `MANUAL_PATH=/path/to/manual.pdf` optionally substitutes your own reference; the default fixture is an original two-page synthetic PDF.

See [VALIDATION.md](VALIDATION.md) for observed checks and [DIRECTION.md](DIRECTION.md) for the new scope. The earlier CutLedger roadmaps are retained as reference documents only. This is AI-assisted personal development; no evaluation approval or live fabrication validation is asserted.
