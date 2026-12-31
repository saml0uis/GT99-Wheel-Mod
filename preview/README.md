# GT Auto wheel preview • source gate 1

This is a developer build for a disposable test garage. No retail executable change, career migration, purchases, patches or game assets are in this repository.

## Try it

Use GT Mode → GT Auto → Shop → Tires & Wheels → Wheels. Q/E cycle All, GT2, GT3 and GT4. Left/Right cycle source codes and OEM. Up/Down, scroll or click to change wheels. Tab starts an ASCII search across names, codes and aliases. Enter ends typing. F or Reset returns to factory appearance. Esc leaves text entry first, then closes the sheet. The highlighted design is a preview only. The shop sheet never returns a purchase outcome.

On this workstation, run the lab's Shop.cmd and choose 2 (NSX), 3 (Vantage) or 4 (Prelude). The lab mounts only the files needed for these routes. The donor reader opens a separate, previously disposable full content tree using WHEEL_CONTENT. Keep that tree in place. Other modes in the small fixture can lack files.

## Sources and boundaries

- `apply_gate.py` stages the changes over the earlier paired experiment. `wheels.rs` replaces the existing native wheel sheet. Existing GT Auto categories, input, turntable, renderer and credits remain in charge. The wheel row is opened to GT3 and GT4. Native GT2 exclusions and unrelated shop eligibility still apply. A cross-title car can need the GT2 record its tuning profile references.
- `rims.rs` reads installed OVol index, Car, TexSet, Origin and Source records. On a cold window launch the worker builds the list while the user browses. Headless capture waits for a complete list. The small per-title name and digest cache is keyed by index bytes and schema version. Reads still go through OVol on selection. Restart after changing installed content. No persistent mesh or texture extraction. The existing panel retains only the current preview and its normal hub pictures. No memory soak test.
- Signatures compare wheel meshes, materials, texture data, dimensions and variants within each title and source family. Shop pictures compare decoded pixels, standalone sets compare stored inputs after OVol unpacking. Identical aliases remain searchable. Exact comparisons deliberately keep different atlases, carriers and representations separate. These counts do not measure visually unique designs. Filename codes are filter labels. No mapping from a prefix to an unverified real-world brand, price or original availability.
- GT2 shop uses native 48×48 hub pictures. GT3 reads both disc wheel and car-file sources, with the native inflated day car as carrier and its tyre opening for rim scale. GT4 requires both matching menu and LOD sets to parse and draw. The preview fits the LOD model into the native CAR4 assembly, authored menu data is checked and included in identity. No separate menu icon renderer yet. Independent models use a compatible installed carrier per title. A carrier supplies the visual tyre/brake parts the rim file lacks. This can change sidewall appearance and is not an original shop fitment claim. GT2 and GT3 have no invented separate GT4 brake assembly.
- Selected donor layers are placed at the recipient's four centres. Axis-specific scaling uses that corner's tyre envelope. No setup or physics values are set. The preview restores the entire original drawing on a failed fit. The floor includes the fitted wheel bounds. Static preview is independent of the free-drive experiment.
- `brake.rs` separates the GT4 centred rotor sprite from the offset caliper sprites in the paired free-drive diagnostic. It retains range ordering, original texture/material facts and wheel-local orientation. Unsupported batches refuse. The caliper gets the same pose with spin zeroed before wheel rotation. No manual left/right angle. Only the earlier GT2 matched-donor test path exercises this in motion. General race selection, replay, glowing brakes and other brake formats remain future work.

## Measured on the disposable local volumes

| Title | OEM entries | Independent models | Hub pictures | Merged aliases | Ineligible car records |
|---|---:|---:|---:|---:|---:|
| GT2 | 1,080 | 0 | 182 | 405 | 0 |
| GT3 | 184 | 423 | 0 | 142 | 3 |
| GT4 | 729 | 1,159 | 0 | 70 | 8 |

3,757 selectable rows plus Original. GT3 includes car-associated wheel files beyond the earlier 209 separate-disc sample. GT4's 36 unpaired open variants remain outside the paired list. The 11 ineligible car records did not pass the four-corner/texture checks. OEM counts can include installed race modifications and editions. Validation is layered. These are catalogue candidates with final load and fit checks on selection. No exhaustive rendering of all combinations.

The first timed scan took about 24.6 seconds in the optimized development build. Three metadata files used 400,886 bytes. A warm launch spent about 1.1–1.8 seconds on the registry, including standalone model validation and retries. No benchmark guarantee.

Native scripted GT Auto captures at 1600×900 with the TV filter off.

| Recipient | Confirmed selections |
|---|---|
| GT2 NSX Type R '92 | GT4 Prelude Type S '96, BBS_001W, GT3 BBW001_S, GT2 BB001--S, factory reset |
| GT3 V8 Vantage '97 | GT4 Prelude Si VTEC '91, BBS_001W, GT2 BB001--S with BB code filter |
| GT4 Honda Prelude Type S '96 | GT3 BBW001_S, GT4 BBS_002W, GT2 NSX alias |

Ten fits. After cancellation all three still had one unchanged current car and 10,000 Cr. Both disposable save folders remained empty. A sparse donor tree with valid cached metadata but an absent gt4-hond0038 car file showed the original and logged the failed OVol read. The Vantage with the GT2 BB picture has a coloured inner edge that needs checking before sale. Do not treat static fit as dynamic clearance certification.

Separate matched GT4 Prelude → GT2 NSX free-drive run matched all 219 simulation ticks and 16 pose traces against stock. Right-front disc spin went from 0 to 2.233476 rad at zero steer with identical caliper basis. At 0.260010 rad steer the basis changed, spin stayed zero. Stroke varied. Camber was zero in this sample. The recipient front/rear radii were 0.299805/0.313721 m and width 0.214844 m. This test did not drive a saved purchase.

## Reproduce

Use the pinned source and offline prerequisites in the repository README. Stage a fresh snapshot using `prepare.py`, then apply this gate before Cargo. Run these commands from the repository root in PowerShell.

```powershell
python -c "from preview.apply_gate import stage; from pathlib import Path; import sys; stage(Path(sys.argv[1]))" $src
cargo build --offline --manifest-path "$src\Cargo.toml" -p game-app --bin wheel-proof
```

Use your own independent test content and the matching game assets built by the base instructions. Mount GT2, GT3 and GT4 under the disposable executable's content tree, with an empty separate saves folder. Set WHEEL_CONTENT to a complete disposable content root with the same title versions. Never direct the game at a production installer destination. The tiny lab fixture also includes gt2-ldvan for the Vantage and gt2-h2mpn for the Prelude. For manual preview run `wheel-proof.exe --skip-title --test-garage gt2-hnsrn --saves .\saves --no-record` from the disposable app directory.

For the three captures, from repository root, use a fresh output folder and set $play and $out to absolute paths.

```powershell
$env:RIM_CLEAR='1'
$cases = @{GT2='gt2-hnsrn';GT3='gt3-am0006';GT4='gt4-hond0001'}
foreach ($n in $cases.Keys) {
  & "$play\wheel-proof.exe" --headless "$out\$n" --script ".\preview\$n.txt" --size 1600x900 --test-garage $cases[$n] --saves "$play\saves" --no-record *> "$out\$n.log"
}
python .\preview\check.py $out
```

For motion use the existing `compare.py` recipe with RIM_MATCH=1, donor gt4-hond0001 and camera rim-right, then pass that comparison folder as the second argument of check.py. Scripts and labels describe these test volumes only. No particular donor, maker or recipient is required by the browser.

## Next gate

Use durable source IDs, exact variant and per-owned-car identity instead of transient preview ordinals. Verify purchase, reset, missing content, save/reload and indistinguishable twins. Share the fitted assembly with all three race renderers and prove both sides, steering, camber, braking, rotation and replay there before considering retail integration.
