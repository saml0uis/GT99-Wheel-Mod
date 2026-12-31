# Retail wheel catalogue • Gate 5, partial

**Real retail menu hook demonstrated. Full catalogue UI still open.** This is an offline, disposable Windows experiment. No installation or release. Keep the lab scratch data off live machines. The native game runs with its own GT Auto menu, wheel controls, turntable and test garage. No source-built game and no separate browser needed.

## What changed

- `catalogue.rs` inventories installed GT2–4 content with the OVol and title readers. `facts.rs` signs decoded OEM wheel geometry, transforms, materials, textures and axle envelope including bulk mesh and texture blocks. The older experimental keys didn't include those blocks. Exact matches within a title and type retain searchable aliases. Source code prefixes are codes. OEM maker is the donor car's installed maker, not a claim that Honda manufactured the wheel.
- Keys contain the catalogue revision, title, family, digest and source identity. The menu index is never the design key. Cache entries are for browsing. `stage.rs` reopens both requested IDs and recomputes their signatures before writing scratch output. Absent or changed assets stop the test. Do not migrate a removed donor to a visually similar entry.
- `stage.rs` appends two free GT2-compatible addresses, two private turntable pictures and two separate full-width thumbnails. Original remains 1, BB 001 remains 2 and the 180 sold rows keep the same native IDs and order. Scratch addresses are allocated from the available namespace and only last for this render. They must never be installed on a save. Original gallery records remain in place. The car's original DbWheel supplies Normal and RM spacing (1 and 2 on the test NSX). No setup bits are allocated. The body and wheel centre/radius records stay in place. The full visual body record does change to add the preview layers. 17,911 index keys were checked with differences limited to the GT2 car, its texture set, the common shop pictures and the GT2 car database.
- `Menu.asm` is maintainer-owned logic. `Native.py` verifies the exact 0.9.3 executable, module code digest, script, stage tool and pristine scratch hashes. It creates temporary separate read-only labels and execute/read code in the disposable game. New rows use the game's own strings, grouping and Blocked state. The original native price/purchase path remains available only on the existing rows. A separate thumbnail key is created in the formatter's temporary key. This avoids displaying the preview atlas in the grid. The new maker group is actually reachable through the game's existing PageNext/PagePrev actions.
- A second interface limits the 48×48 hub copy to tagged preview layers. The private images have one extra row outside their UVs and an in-memory selector. Stock selections leave them at their original values. This also keeps the GT2 inner lining in stock views and hides it for a donor. The early split-atlas version differed on four pixels of BB 001 when donor order reversed and is rejected.
- The lab uses the installed GT4 rim, rotor and caliper geometry with simplified GT2 materials. Face clearance uses 98% of the host hub radius and 1 mm behind the original plane, with the same scale for the brakes. These are visual fit parameters only. Original NSX outer tyres remain. No matched GT4 tyre, independent caliper animation, physical changes, RM body test, or GT3/4 recipient proof here. The native menu path is for GT2. No driving test.

## Local inventory

| Source | OEM | Independent models | Pictures |
|---|---:|---:|---:|
| GT2 including the installed expansion | 1,314 | — | 182 |
| GT3 | 191 | 423 | — |
| GT4 | 736 | 1,159 | — |

4,005 catalogue rows, 369 aliases, 11 OEM skips. Picture variants include unsold art. This is not 4,005 ready-to-fit designs. The scan checks source model availability, including GT4 menu/race data. The only staged render path here is for a restricted subset of GT4 OEM models with supported face UVs, brakes and geometry. The 905's UV mapping and an Acura with two full UV domains were refused. Cold scan 17.76 s, warm scan about 1.2 s with identical JSON. No extracted asset cache for the catalogue. This experiment itself uses independent copies of GT2.

## Evidence in Wheel-Lab / Retail5

| Directory | Result |
|---|---|
| stockpad | Stock retail capture. Replaces the blocked A press with a neutral pad interval so it cannot trigger a native sale. |
| native-52346cf561 | GT4 Prelude Type S '96 then NSX Type R '02 on a GT2 NSX Type R '92. The shop showed GT4 / HONDA, the separate design pictures, donor and ID, Preview only, and 182 and 183 of 183. |
| native-bcc9b0ad3f | Reversed lookup. Same addresses, opposite keys. Labels and rim rendering followed the selections. |

The native entry point is Windows retail `game.exe` in a disposable clone, with `--headless`, `--test-garage` and the built-in script interface. The script uses pointer navigation to enter GT Auto and open the wheel sheet. Once there it connects a simulated controller at rest and uses D-pad, shoulders, A and B. LB/RB are the game's PagePrev/PageNext actions. The game renders L1/R1 prompts. No physical controller or desktop driving. The longer first run caught a swallowed D-pad event when input arrived on the connection frame. See `native.txt` for the corrected sequence.

`verify.py` checks 1600×900 retail renders. In each ordering the car panel matched the control at Original, BB 001 at three angles, return to Original, exit and the reopened sheet of car 1 after switching from car 0. No snapshot of every GT2 wheel. At matching frame times the two donor orders differed by 2,008 and 1,583 pixels in the panel, inside the wheel area. A on the second donor kept the preview text and group, LB returned to the previous maker, RB returned to the new group. Log checks recorded 2 cars, 10,000 Cr. both before switching and afterwards. The garage is transient. No GTLS files. The shared vehicle model is staged for the session, so the two rows can be seen by both eligible cars. A twin does not inherit the selected look. This does not prove a per-owned-car runtime binding, AI isolation or a naturally installed persistent inventory.

Source game hash `21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599`. Temporary lab image hashes were `7bfdb2daa5e563468a8de1e69f0af55a192b4a3003d1e631af6ed4e30c7bfca0` and `0bf63d72aacb59516fd3d888f8d9521ec707bf54b7ae54dd0290386ad64d0377`. No game binaries stored in this repo. 1,266 content files plus the executable matched the pristine GT2 reference after restoration. Direct missing-ID and mismatched signature tests stopped before activation. The staging helper's missing donor diagnostic and a harness lock were added after the captures. The successful staging was repeated, without rerunning the game for those diagnostic changes.

## Recheck

Use the existing lab only. Local tools were compiled with Rust 1.92.0 x64 MSVC, edition 2024, optimization 2 and the Gate 2 debug dependency directory (ovol, cardb, title_gt3, title_gt4, serde_json, native zstd). Menu.obj was assembled using Visual Studio 2022 ml64 14.44.35207 `/c /FoMenu.obj Menu.asm`. Only the exact reviewed code section in that object is accepted. Python and Pillow here are maintainer test dependencies. No end-user package. The lab config holds the donor volume path, recipient, control script hash, tool and pristine content hashes. Keep these private and local. The GT2 staging destination is a second complete, independent copy. Only the final run temporarily changes the first disposable fixture. Do not launch another instance or interrupt during a render. A forced termination requires manual inspection of the lock and restore directory.

```powershell
Set-Location D:\Gt99\Wheel-Lab\Retail5
$src = 'D:\GitHub\GT99-Wheel-Mod\retail-catalogue'
python -B "$src\verify.py" stockpad native-52346cf561 native-bcc9b0ad3f
# Optional new disposable capture. Keep all other game instances closed.
$keys = Get-Content checked.txt
python -B "$src\Native.py" $keys[1] $keys[0]
```

## Remaining interface work

1. **Catalogue navigation.** The verified hook reaches wheel-row construction and the hub picture copy. It has no control over layout, interactive selection, scrolling, focus or search. Retail `systems/menu/src/gtauto/wheels.rs` (source reference dae546d, lines 18–25, 79–180, 184–245) computes grid rectangles, highlight and purchase against a single contiguous list. Maker grouping is a jump, not a filter. A menu title alone would misrepresent this. Next prove a screen-local index list and translate visible selection to backing row in draw, D-pad, pointer, confirm and `gtauto/draw.rs:194` together. Use shoulders for actual title tabs, a controller-accessible maker chooser and a search dialog with an on-screen keyboard. Close must drop the state. First test the same two entries plus Original, including an empty result and switching back. Do not start purchases first.
2. **Dynamic fit.** Preloading a mesh per design into the shared model cannot scale. The next renderer interface must supply one bounded per-turntable assembly keyed by the actual recipient, source and paint revision, and clear it on focus changes. Validate tyre, rotor and caliper transforms before expanding donors or recipients. See `systems/draw/src/wheels.rs` and `convert/conv/material.rs` for the much narrower current hub operation.
3. **Packaging later.** Keep the logic manager-reviewed, version-pinned, derived locally from verified input and separated from label data. This proof requires vanilla layout and refuses Events-patched images. A manager recipe must compose from the pristine backup, allocate non-overlapping regions and validate both features, upgrade and restoration together. No native stock .gtmod logic support assumed. No user-provided machine code. A transient lab overlay is not suitable for installation.

Reference source landmarks also include `systems/game/src/garage/wheels.rs:66–100`, `systems/physics/profiles/classic/cardb/src/wheels.rs:27–104` and `systems/input/src/lib.rs:234–257`. The retail hook is grounded in the exact local image and observed behavior. Source references alone are not an ABI guarantee.