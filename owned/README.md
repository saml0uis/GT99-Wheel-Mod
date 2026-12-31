# GT Auto wheel ownership • source gate 2

Only for a disposable Windows source build. It changes the native GT Auto wheel sheet and the lab career format. There is no retail installer, binary delta or shared game data.

## Test the shop

Use the local lab launcher `Owned.cmd`. The first garage starts with two NSX Type R '92 cars, a V8 Vantage and a Prelude. The next launch reopens the existing lab career. The launcher points to an independent writable installation and the existing disposable full donor content tree. The small game volume set only supports the test routes.

GT Mode → GT Auto → Shop → Tires & Wheels → Wheels. Browse with Q/E, Left/Right for code, Up/Down for design. Tab to type, Enter to finish typing. Wait for the turntable. Enter to review, Enter again to purchase, Esc to cancel. F returns to the installed selection or selects factory wheels when already fitted. Review and confirm factory restoration the same way.

A new set costs the existing GT2 wheel price of 2,000 Cr. A removed wheel is gone. Returning to the originals costs nothing. The class, parts value, tyre setup and credits for unrelated cars stay unchanged. GT2 shop pictures on eligible GT2 cars still use the native wheel database, inset bits and setup word. GT2's eight excluded cars and native unsold rows retain their restrictions. All other supported fits use visual data on the owned entry.

## Save boundary

- The first successful order enrols the career. GTLS v18 in this lab is private to this source experiment. Never open this career in an older build, mix with live saves or share its writable folder. Preserve earlier careers separately. Restoring a backup also restores that save's entire career state.
- A 128-bit random namespace and monotonic serial counter are part of GARG. Each car carries its serial and optional design key inline. A serial is not reassigned on sale. Zero is only for an unassigned car without a custom fit. In-game career copy renews the namespace. Literal file backups are the same career. No global model override, external identity ledger or custom data in unused setup bytes.
- Only the content key travels with the car. It identifies source title, source type, digest and catalogue code. Each visual load checks the OEM wheel signature, image pixels, standalone model bytes or GT4 model and menu bytes against the design key. A change of canonical alias can cause an unresolved key. Missing or changed sources do not auto-substitute. An unavailable selection stays on the entry until replaced or explicitly cleared. Installation-dependent catalogue order never enters the save.
- The displayed body/selection must match the order. The draw side acknowledges only a successfully fitted panel for that selection. The game checks the current desk entry, remaining credits and donor again. It mutates a clone, drains prior writes, locks the lab order path, compares the previous career on disk, checks a native save round trip, then uses engine-storage's whole-file replacement and backup before promoting the clone. One game per test folder. This is a synchronous lab transaction and not a general concurrent-save protocol.
- Wheels in the garage and GT Auto are resolved on the actual OwnedCar. Race snapshots carry a design only for the player entry selected by the game, checked against its rendered body. Other grid slots do not receive this value. The draw layer assembles at the recipient wheel centres, updates axial and radial scales and uses the native pose. The GT4 rotor rotates while the split calipers follow the wheel with spin zero. No changes to physics, gearing, suspension or grip.

## Developer reproduction

Use the pinned Gate 1 environment and a fresh archive as described in [the preview notes](../preview/README.md). Apply `preview.apply_gate.stage` first. From the wheel repository root:

```powershell
python -c "from pathlib import Path; from owned.stage import stage; import sys; stage(Path(sys.argv[1]))" $src
cargo build --offline --manifest-path "$src\Cargo.toml" -p game-app --bin wheel-proof
```

The changes in edits.json are exact-context edits to the staged snapshot. owner.rs and order.rs contain the added transaction and confirmation logic. Use the pinned Rust toolchain, including the lockfile's getrandom 0.4.3. Place the test executable beside the independent test content, a WHEEL-LAB marker file and an empty directory named saves. Point WHEEL_CONTENT at a read-only donor source. Pass --saves explicitly and use --no-record. Keep the developer override environment variables RIM_TARGET, RIM_VOLUME, RIM_DONOR and RIM_MATCH unset. Set WHEEL_TRACE=1 only for diagnostics. The independent read_career.py tool checks a v18 file's checksum and reports its stored ownership data without modifying it.

## Native evidence

In the disposable app folder run `python <repo>/owned/verify.py .` against the original evidence before reusing those test profiles. The checker is read-only. Each named capture folder has an adjacent .txt input and .log output. The local launcher has a --check mode using a separate check-case folder. Headless runs exercised the native game, renderer and menus. The full manual window was left for user testing.

| Proof folder | Observation |
|---|---|
| check | Launched Owned.cmd --check. The four starter cars and the native shop were present. |
| purchase, reopen | Two GT2 NSX cars had identical native entry bytes. Cancel left 10,000 Cr. The second confirmation bought GT4 Prelude Type S wheels on serial 2 for 2,000 Cr. Restart showed Installed at 8,000 Cr. paid.gtls is that checkpoint. |
| switch, stock-drive, sold, reset | Selected serial 1 with stock wheels. Returned to 2, sorted the display by power, sold 1 for 16,700 Cr. Serial 2 moved to file position zero, retained its fit across restart, then reset free at 24,700 Cr. The backup has its prior choice. Sorting alone changes the list view. |
| missing, missing-drive, restore-source | Same checkpoint, donor volumes absent. Original wheels shown. Bytes retained, donor returned on restart with no charge. The 233 state hashes matched fitted-drive tick for tick. This is one fixed input sequence. |
| fitted-drive, duel | Sixteen GT4 layers on the GT2 player in free drive. The front caliper steered with zero spin. The debug-only WHEEL_CONTROL_GRID headless control requested five same-model native rivals. The race renderer shared a stock field car with no fitted roles. Grid start only. |
| read-only | Blocked creation of the temporary career file. The game refused the sale, retained 10,000 Cr. and created no career. |
| native, native-reopen | BB001--S on an eligible GT2 NSX. Original setup word 0x00010273 after purchase, native ID 65651 after masking inset, no custom design. |
| edge, picture4 | GT2 BB001--S on GT3 Vantage and GT4 Prelude. The borrowed tyre interior sampled the donor paint atlas. Neutralising that strip for cross-title pictures removed the coloured edge without touching the hub, native GT2 or OEM geometry. |
| vantage-drive, prelude-drive | GT3 Vantage with a GT2 picture mounted 12 layers. GT4 Prelude with GT3 BBW001_S mounted eight. Both completed the short native steering sequence. |
| final, final-reopen, final-gt3, final-picture, paired | After adding asset rechecks, repeated the NSX purchase and restart, reopened both other types and bought paired GT4 BBS_001W on the GT3 Vantage. Rechecked launcher and AI grid. |

### Limits

The [GT2–4 catalogue counts](../preview/README.md) remain 3,757 candidates on these volumes. The game performs per-fit validation. Native sales restrictions, eleven ineligible car records, unpaired GT4 models and other unsupported geometry still limit availability. Independent rim sets use an installed same-generation carrier for missing tyre or brake parts. Its appearance can vary with installed content. The separate GT4 menu model contributes to identity, the LOD model is fitted. Only GT4 donors have the split brake assembly here. GT2 pictures are still low resolution.

The evidence does not certify every combination, extreme suspension clearance or brake heat, nonzero camber, replay or split-screen playback, external concurrent writers, power-loss recovery or retail save compatibility. The lab stores no retail patch. Keep this workspace and the proof careers isolated.
