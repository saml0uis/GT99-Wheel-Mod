# Retail GT Auto • Gate 7

Working private 0.9.3 lab, **GT2 recipients only**. Do not install into a personal game, transfer these profiles alone or distribute the staged files. This extends [the retail catalogue](../retail-views/README.md) and supersedes the single donor experiment in [Gate 6](../retail-race/README.md). All test captures come from retail game.exe with a local shop extension. No replacement source build or external picker.

## Shop

GT Auto → Shop → Tires & Wheels → Wheels. L1/R1 cycle All and installed generations. X (west) opens maker/source, Y (north) indexes initials, D-pad moves and A (south) drills down or opens confirmation. B returns. Original lives at the top of All. Normal native purchase and fitting apply. The shop and confirmation show the donor. The success toast still formats the internal retail finish code. Pointer interaction inside the list, physical hardware and localization are unverified.

The tested installation exposes 3,576 designs plus Original.

| Game | Available | Representation |
|---|---:|---|
| GT1 | 265 | OEM faces from car records |
| GT2 | 1,069 | 180 unchanged retail shop addresses plus 889 OEM faces |
| GT3 | 564 | 172 OEM and 392 independent sets |
| GT4 | 1,678 | 572 OEM and 1,106 independent sets |

Source prefixes are codes. A donor car manufacturer does not identify the rim manufacturer. Counts represent accepted catalogue choices and can include shared geometry. All four corners must pass together. Of 2,509 GT3/4 source candidates, 267 were withheld (222 unsupported material layouts, 27 flat/deep, 5 out of bounds, 5 missing rim, 6 ambiguous brake layouts, 2 UV bounds). No picture substituted for a rejected 3D design.

## Geometry and brake motion

- forms.rs reads installed OVol records, reusing the title converters for independent sets. Each corner resolves by wheel.place and its own part indices after the title's adaptation. Only byte-identical packets share storage. The 905 OEM has four distinct packets in corner order. Left/right triangle counts including brakes are 148/80 on both axles. Measured source depths are 53.12 mm front and 56.24 mm rear.
- Each packet has an atlas plus an indexed-source triangle expansion of at most 1,023 vertices, quantized to 8 bits. This retains geometric depth and distinct side batches. It approximates materials, without full reflections, heat glow or source LOD switching. GT3 sets in this path have no separate brake geometry.
- For accepted GT4 geometry, the centered quad is the rotor. Two offset quads are the caliper. Count and topology are checked on every corner. Blend/BrakeGlow is not used to decide motion. The rotor and rim go through the ordinary spinning hub transform. wheel.wgsl reconstructs the caliper frame from the moving axle direction, handedness, translation and projected world up. It follows steer, camber and stroke without wheel roll. Body pitch relative to world up on slopes remains an approximation.
- stage.rs keeps recipient wheel definitions, tread shell, original sizing references and body. It stages a tagged surface at each hub. Shop.asm resolves just the active donor and corner into a private render texture (20 KiB per corner) on demand. A separate thumbnail key is used only for the grid. Ordinary wheels keep the original face path. 1,108 of 1,110 clean GT2 records accepted the host geometry checks. Exclude gt2-a26ss and gt2-gtprz from testing. A recipient availability guard is needed before offering purchases on any unprepared host.
- Geometry compilation happens offline across the catalogue. The live lookup is on demand, raw source decoding is not. In this fixture the read-only bank in the local image is 117,657,600 bytes. Keep this strictly local. A manager build should use a bounded external cache, lazy conversion and visible per-asset failures.

## Persistence

The native v2 GTLS career stores ownership and wheel word on the individual car. The game handles payment, restore and native save. No save editor, mutable garage-index binding or per-model substitution is used. The installation's paired rows.json and rows.backup keep append-only donor identities (title, family, digest and code). New addresses follow the native range. Normal and RM spacing remain native (2 and 1 across the 180 rows). Missing entries become unsold holes. Reordering a view cannot reassign a saved address. Keep this ledger with the installation and every backup. A different independently generated ledger may map a transferred save incorrectly. Foreign profile detection and vanilla downgrade are outstanding.

mount.py rechecks the bank, source indices, file presence, sizes and timestamps on lab remount. Changes require a rebuild or exclude the affected title. This is not continuous polling or a content-authentication guarantee. Failed preparation rolls back ordinary file exceptions. If interrupted, keep the pending snapshot and session lock for manual recovery. Do not use this as a crash-proof installer. Manager integration needs a coordinated image/data transaction, verified host availability, remount on content changes and preflight against the correct ledger.

## Reproduce in the marked disposable lab only

Root is D:/Gt99/Wheel-Lab/Retail5. The clean reference is game/. The disposable work/gt2 volume is shared scratch with previous experiments. Never mix it with another gate's image. No real save path is required. No assets, compiled executables or career records belong in this repository.

1. Use the Gate 5 local index, image banks, metadata and guard files. Rust 1.92 MSVC builds forms.rs against the lab's ovol, title_gt3, title_gt4, serde_json and flate2. Set WHEEL_CONTENT to the local donor content directory and run forms.exe in the lab. Do not overwrite a bank attached to an existing ledger. Build stage.rs against ovol and cardb, assemble Shop.asm with ml64 /c as Shop.obj. Review object and helper hashes in mount.py for any rebuilt outputs.
2. Provision a private clean GT2 work volume and both WHEEL-LAB markers. Stage the host records once with stage7.exe --carriers using the lab allocation list (empty on a fresh provision). Run python path/to/retail-shop/mount.py in the marked root. WHEEL_SIDE=1 enables the evidence-only side chase camera. The post-test lab has this camera, ordinary materials, and the complete catalogue.
3. Use garage7/game.exe as the entry point, working directory garage7, with --game <root>/game/content/game --ovol-root <root>/work --saves <root>/profile7/<new-test-name> --no-record. Isolate APPDATA and LOCALAPPDATA under the lab too. Use --test-garage gt2-hnsrn,gt2-hnsrn on the initial boot only. For scripted replay add --headless <new-output> --script <script> --size 1600x900 --quality low. Do not mount while running. Scripts contain fixture-specific cursor positions, never runtime donor selection logic.
4. Run verify.py from the marked root after returning to the complete normal mount. This read-only check validates 8,968 mounted corner payloads, selected native words, logged assertions, captures and final simulation state. Script outputs, profiles, logs and render data stay in the lab.

## Recorded trials

| Output | Observed |
|---|---|
| gs02 | New twin NSXs. GT4 Peugeot 905 Race Car '92 selected through the maker list and bought for 2,000 Cr. 8,000 left. |
| gs03 | Fresh process with gs02 career, ordinary Trial Mountain 30 Laps start. Steer -11.03°, spin 137.6° at turn2, 27 mph. |
| gs04 | Copy gs02 to twin7. Switch to the stock twin and buy the independent GT3 AM0008 set. 6,000 Cr left. Both distinct fits saved. |
| gs05 | Copy twin7 to sale7, sell first car. Surviving twin races with AM0008. |
| gs06 / gs09 | Copy sale7 to reset7, restore Original for free at 22,700 Cr. Separately reopen sale7. Fitted cursor and preview agree at 1510/3577. |
| gs07 / gs08 | Copy gs02 to offline7. Omit gt4-peug0014 and gt3-ha0020 via mount arguments to simulate unavailable donor rows. Retail logs own-wheel fallback. Remount normally. Same profile recovers the 905 with no repurchase. Stationary frames in gs03 and gs08 match pixel for pixel. |
| gs10 | Copy gs02 to probe7. WHEEL_BRAKE_PROBE=1 on remount temporarily colours both caliper quads magenta and a rotor sector green, overriding transparency for visibility. Compare speed and turn2. The front green sector moves from below to above the hub, magenta stays on the forward side. Normal materials restored afterward. |

Final player simulation records in gs03/07/08/10 match exactly. For the same rival roll, all six final car records in gs05/07/10 match exactly. Different AI rolls between other launches are expected. No identical AI was rolled, no race finish or RM purchase was tested, and the one NSX does not establish every recipient's clearance. The diagnostic is a real rendered comparison, not a numerical camber sweep. The clean reference's 1,267 files match the disposable baseline with zero saves. No manager packaging or release in this gate.
