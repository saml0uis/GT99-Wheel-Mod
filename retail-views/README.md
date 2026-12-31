# Gate 5 • Retail GT Auto catalogue

**In-client navigation and preview demonstrated on retail 0.9.3. Private test only.** This supersedes the menu limitations in [the first row hook](../retail-catalogue/README.md). The executable under test was the local retail game with reversible changes in a disposable fixture. A browser, replacement game and user compilation are not involved in menu operation. The lab tools are maintainer tools. There is no installable release or career feature in this gate.

## Using the shop

From GT Auto → Shop → Tires & Wheels → Wheels, start on All / Original. The game shows the active generation in brackets.

| Input | Action |
|---|---|
| LB / RB (L1 / R1) | Previous or next of All, GT1, GT2, GT3, GT4. Wraps. |
| D-pad | Move through the six-column grid and scroll. The selected wheel previews on the turntable. |
| X (west) | Choose a source or a donor maker. OEM is the installed donor car maker. Sets are separate model records. Code groups use source prefixes without inferring brand ownership. Shop selects native GT2 stock. |
| Y (north) | Index the current list by model initial, including a non-letter bucket. Within an OEM filter the maker prefix is removed when present. This is an initial index, not full text search. |
| A / Cross | Enter a filter. No purchase action on designs. |
| B / Circle | Step back through filters, then close. Original at the beginning of All returns the factory preview. |

The test uses the game's own pad snapshots. Only entry to GT Auto, opening the wheel sheet and switching the test garage are scripted separately. No physical controller, mouse filtering, interactive driving, or desktop setup tested. Pointer selection of filtered rows is deliberately suppressed in this controller proof. The menu uses Latin text from the installed names, source IDs, and the retail font. Long maker labels abbreviate on the grid. Use the selected row for the full source.

## Actual menu on this fixture

| Generation | Donor pictures or 3D | Separate model sets | Existing GT2 shop | Total |
|---|---:|---:|---:|---:|
| GT1 | 265 | — | — | 265 |
| GT2 | 889 | — | 180 | 1,069 |
| GT3 | 191 | 422 | — | 613 |
| GT4 | 736 | 1,154 | — | 1,890 |

3,837 selectable wheel entries plus Original. These counts are rows, not globally unique designs or a claim that every option has a 3D fit. 3,655 new 48×48 picture previews, 180 native GT2 pictures, two full rim and brake mesh previews (GT4 Prelude Type S '96 and NSX Type R '02). The latter use the earlier 3D adapter with GT2 materials. The broader catalogue uses the native picture mechanism and explicitly says so in game. All retain the GT2 host's outer tyres. A single front face and default palette cannot represent axle-specific appearances, full materials, every finish or a spinning brake assembly.

- The installed GT1 volume yielded 384 OEM records and 329 candidates after the first signature pass. Its adapter builds a common 16-sided mesh, with the design encoded in UVs and each donor texture (OpenGTLegacy dae546d, content/titles/gt1/src/draw/car.rs lines 295–403). Sampling the actual front fan retained different designs with the same name. After skipping one untagged record and grouping 63 more identical same-maker pictures, 265 reached the menu. GT2 similarly omitted 24 untagged entries including background records and grouped 401 further picture aliases. Aliases retain their source keys in the local view metadata. Native GT2 availability comes from sold rows, not every picture in the volume.
- GT3 and GT4 use the installed OEM drawing or assemble an independent model against a same-title carrier before front projection. GT4 requires both menu and race sources. One GT3 model gave an empty picture and five GT4 models lacked a resolvable rim. They were excluded. The first inventory also skipped three GT3 and eight GT4 OEM records. No guess at whether a code denotes an aftermarket brand. Artwork from locally available cars and models stays in the lab.
- GT1–4 donor volumes are the full lab install, including the GT2 expansion. The recipient is a clean GT2 test garage with two GT2 Honda NSX Type R '92 cars. Stable keys contain the title, source kind, digest and source ID. Row numbers and generated GT2 addresses are private to one render. Do not store them in a career. Normal / racing spacing is still taken from the stock DB row (1 / 2 for this host). No setup bit reuse.

## What runs in the game

`Views.asm` extends the tested list, thumbnail and picture handling with controller input, virtual count and grid lookup, titles, captions, and a cursor reset at open. `views.py` compiles 3,412 read-only views from the installed records. The view stores checked native row indices. The native selected row remains the actual model row used by the panel. No native vector ownership is exchanged. Title and maker are grouped together even in All. A separate, writable view offset and filtered cursor serve the one open shop. The tab and menu code does not depend on a specific donor name or row number. The optional two 3D keys and recipient belong to the fixture, not the lookup logic.

`mount.rs` stages the test records and verifies the original sold prefix, setup-independent wheel records, texture table and unchanged hashes for unrelated records. `Controls.py` accepts only the guarded local fixture with known game, tool, module and script hashes. `bank_guard.py` checks index revisions, file inventory, sizes and modification times plus hashes of the local banks and metadata. This detects ordinary content changes. It is not integrity protection against same-size, timestamp-preserving tampering. Stale input must be rebuilt. No native save or transaction hooks. Earlier comparison scripts in retail-catalogue do not drive these views.

Input routing corresponds to systems/input/src/lib.rs 234–257. Native grid, selection, scrolling and hints correspond to systems/menu/src/gtauto/wheels.rs 79–265. The actual trim lookup is in gtauto/draw.rs 194–195. An early renderer crash exposed a live Page register across the row calculation. The corrected adapter preserves it. Both final runs exited normally and restored the fixture.

## Recheck on the existing lab

The two evidence runs use the same temporary image, SHA-256 `9185ecf3cf464d28b27cb03467d680d1194faa0d5f014a5b4d87d0d60e32d21e`. Stock is `21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599`. All 1,266 content files and game.exe matched the reference afterwards. No GTLS files. The test used the retail entry point with --headless, --test-garage, --no-record and --script, 1600×900. Fixture scripts use pointer coordinates only to enter the shop, then pad actions and screenshots.

```powershell
Set-Location D:\Gt99\Wheel-Lab\Retail5
$source = 'D:\GitHub\GT99-Wheel-Mod\retail-views'
python -B "$source\verify_views.py" shop-99e5f35b85 shop-f4ef5c83fc views-control
# Optional re-capture in this existing disposable fixture only. Close all game instances first.
$keys = Get-Content checked.txt
$env:RIM_CHECK_SETS = '0'  # 1 selects the independent-set script
python -B "$source\Controls.py" $keys[1] $keys[0]
```

- shop-99e5f35b85 contains gt1, gt1next (DB7 variants gt1-arcade-16 and gt1-car-118), gt2, gt3, gt3-makers, gt4, mesh2, gt4-model, honda, maker-filter, letters, results, cancelled and twin PNG files. GT4 Honda returned 81 rows. A within Honda returned 8. GT1 previews differed from the stock car at 2,577 and 2,101 pixels at the respective camera times. The reference replaces the filtered interactions with neutral input. BB 001 at three angles, Original, reset, cancel and the twin had zero car-panel pixel differences.
- shop-f4ef5c83fc contains bbw, bbw-second (14 GT3 BBW choices), bbs-late (20 GT4 BBS choices) and gt1camaro. Both runs logged a connected virtual pad, 2 cars, 10,000 Cr. before and after the switch and a clean exit. The test checks representative images and every view's index bounds and title membership. It does not visually certify thousands of wheels.
- Use only this marked disposable clone. The backup folder and lock remain for inspection after forced termination. The rendered content is model-wide in the scratch files. The visual selection is transient to the sheet. A stock twin stayed stock on reopening, but a UUID-bound runtime, AI isolation and sustained use in another garage have not been established.

## Build boundary and next gate

Use Rust 1.92 x64 MSVC, the Gate 2 lab OVol, cardb, title_gt3, title_gt4, serde_json and native zstd deps, and VS 2022 ml64 for Views.asm. Only the reviewed module bytes will pass. Mount hashes must be reviewed again after rebuilding. The plates tool uses the same extraction for GT1 and the later volumes in two passes. With WHEEL_CONTENT set to the local donor content root, bank_guard.py rebuilds and seals these private data files. The tested banks were made in separate passes, with the second-pass flag subsequently consolidated and compiled. The full extraction was not repeated. The two raw face banks occupy 38,585,316 bytes together. The picture build took about 134 s for GT2–4 and under a second for GT1 after metadata collection. The staged base volume is about 4.4 MB. The lab retains full isolated copies, uncompressed banks and diagnostics for development only.

The next technical step is a bounded renderer interface for full meshes on demand, then per-owned-car lifecycle and transactions. Preserve the controller view map and keep fallback pictures explicit. Validate against other recipients and content subsets. A future manager-reviewed logic package must compose with Events from a pristine backup and allocate layout jointly. This proof accepts only vanilla 0.9.3, uses a fixed scratch layout, and cannot be installed on an Events-patched game. No public package or deployment.
