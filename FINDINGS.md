# Can GT Auto offer wheels from other games?

**Yes for a visual swap in the source build.** Retain GT Auto and let it select a rim independently of the recipient's tyres. A stock GT2 hub is a textured surface. A GT4 rim includes geometry, textures and sometimes a flat textured face. Some designs will improve dramatically, others will still look flat at close range.

Research baseline is OpenGTLegacy `dae546d700e459fc0fb9b0e0d51baee0a1c46ec5` on Windows. Data came from existing disposable copies of actual installed OVol content. The probe reads indices, native records and individual packed wheel members directly. No disc fetch, full asset extraction, retail EXE change or existing career was involved.

## Installed inventory

| Source | Observation | Consequence |
|---|---|---|
| GT2 SCUS94488 volume | 192 TIM inputs and 192 entries in the dedicated `gt2-wheels` texture set. The existing shop lists 180 and excludes 12. | Retain the original purchase path. Additional validated pictures can appear separately with their status. A picture alone supplies no deeper rim geometry. |
| GT3 SCES50294 | 273 car records. The sampled V8 Vantage `gt3-am0006` has separate rim and tyre parts, 112 triangles in its front rim. Also 209 independent `wheel/*` GTTW members. All 209 parsed as GTM1 at +0x20 and had meshes and draw commands. Examples include `bbw001_s` and `bbw004_g`. | Stock donor rims and a separate pool of wheel designs exist. Standalone rendering, maker mapping and original sale eligibility still need proving. |
| GT4 SCUS97328 | 807 car records. 2,354 independent wheel members, split into 1,159 matching menu/race filename pairs and 36 open variants. After unpacking, 2,349 MDLS sets parsed and produced draws at LOD 0 for the first up to four models. Five open files contained CAR4 and were excluded. | There is more than the stock rim attached to each car. Use each pair together, keep open variants separate until understood. No universal total can be inferred from one install. |

The GT4 menu contains 222 names ending in `w` including families such as `bbs_`, `enke`, `oz__` and `rays`. This is a useful naming clue only. For `bbs_001w`, the race set has four models, 11 shapes, nine texture sets and a 64×64 face at set 3, texture 0. The menu set has four models, two shapes and one texture set. The GT3/4 independent files are archived as Origin + Source, with no ready-to-sell wheel catalogue like GT2's texture set. File counts include duplicates and variants. Draw traversal alone does not establish accurate appearance, manufacturer, price or availability in the original games.

## Render proof and limits

Native `wheel-proof.exe --headless` ran a normal free drive on `gt2-short` with `gt2-hnsrn` (NSX Type R '92). The first control used the source-built app without the modification. All four stock frames from the modified app matched that control byte-for-byte. An initial unsupported vertex-format fallback also reproduced all four controls. The final renderer decodes the donor's Q16 positions before fitting.

- The GT4 Peugeot 905 Race Car '92 (`gt4-peug0014`) provided 142 triangles per left rim and 108 per right. Honda Prelude Type S '96 (`gt4-hond0001`) provided 88 per rim. Both are stock donors. No GT4 tyre, brake, axle or tuning data is fitted.
- Each corner takes its own +X-facing slot 4 rim. Fit the measured maximum YZ radius to the GT2 hub half-size and put the outermost vertex at its original plane. The GT2 hub transform, original fitting bounds, tyre geometry and race rotation remain in place. Reject a mesh that extends through the axle centre. Commit the four draw items together only after validation.
- All 219 recorded state hashes (ticks 0 through 218, last `eabf36786c95ca8f`) and 16 pose samples per run matched the stock run. Left-front steer reached 21.84° at the sampled turn. Its sampled spin changed from 0° to 128.0°, 76.4° and 100.4°. The basis, offsets and both axle fits matched. Diagnostic cameras checked both front faces on the Peugeot and right front on the Honda.
- The same short run is a control for this vehicle and build. It does not prove all vehicle physics, steering extremes, night models, reflections, distance transitions or long-run performance. The source experiment selects a model per process and would also affect another stock copy of that model. Never use that selection mechanism for purchasing or persistence.

| NSX dimension in mm | Front garage | Front race | Rear garage | Rear race |
|---|---:|---:|---:|---:|
| Tyre radius | 299.805 | 299.805 | 313.721 | 313.721 |
| Tyre width | 214.844 | 214.844 | 214.844 | 244.873 |
| Hub half-size | 224.854 | 203.125 | 235.107 | 215.820 |
| Hub plane | 77.637 | 87.646 | 77.637 | 102.539 |

**Visual caveat.** The Peugeot's right centre appears square and bright. Light backing is visible through both designs, and the low-polygon lip is obvious in close shots. No separate GT2 caliper envelope was available from the sampled wheel parts. The rim stayed within the existing outward envelope and no brake component changed. Actual caliper clearance remains unverified. Resolve backing, material and face differences before approving a design in the shop.

## Where the code belongs

Paths below refer to the pinned source.

- `systems/game/src/garage/gtauto.rs:625–634` hides the tile for other titles. `garage/wheels.rs:15–18,60–62,87–124` reads GT2 setup, validates a sale and spends credits. `systems/menu/src/gtauto/wheels.rs:1–79` already supplies a grid and highlighted preview. Keep its navigation and confirm/cancel interaction.
- `systems/physics/profiles/classic/cardb/src/wheels.rs:10–26,56–108` defines the original 2,000 Cr purchase, eight refused cars, maker keys, fit and variant. `systems/draw/src/wheels.rs:1–110`, `convert.rs:48`, `convert/car.rs:22–37` overlay GT2's 48×48 picture. A donor identifier cannot safely occupy that setup word. Bits 8–9 affect race inset.
- `content/titles/gt2/src/draw/wheel.rs:74–110` and `draw/view.rs:845–870` explain hub geometry and why the wheel part list alone misses hubs. `systems/game/src/race_draw.rs:133–146,246–310,316–390,699–760,912–936` handles GT2 centre matches, garage-to-race scaling and spin. Other titles use own-part transforms. A GT3/4 recipient must retain those transforms as well as its own brake and glow parts.
- `content/ovol/src/models/records/draw.rs:123–147,384–414` supplies roles and wheel inputs when present. `content/titles/gt3/src/data.rs:246–289`, `draw/files.rs:558–594`, `draw/view.rs:931–996` place a GT3 rim and tyre. GT3's sampled car had no role facts. Require verified wheel membership, part name and transform.
- `content/titles/gt4/src/install.rs:449–469` pairs Origin input order with Source subnumbers. `vol.rs:133–149` decompresses each member. `draw/car.rs:171–185` stores wheel dimensions. `draw/view.rs:1209–1264` selects each CAR4 slot 4 rim, face texture, scale and orientation independently from slots 7/8 tyres.
- `content/modfile/src/manifest.rs:37–41,199–200` accepts car/track items. A static car variant could change a particular model, but that format provides no new wheel page, dynamic purchases or owned-car state. No stock retail wheel-extension interface was demonstrated. Plan for an upstream feature or an explicitly approved, reversible, exact-version retail extension. No user compilation, replacement game build or generic executable payload in a content mod.

## Next gate

1. Add a **preview-only** GT Auto selector on a disposable source build. Default to Original, offer All and installed-game tabs, search and filters for known wheel maker, donor model, source type and finish. Offer every validated design including OEM and independent aftermarket options. Use the donor's name for unknown OEM entries. Keep uncertain sources visibly unclassified. Preserve GT2 exclusions until checked. Cancel must restore the prior preview without a charge.
2. Pair GT4 menu and race resources by source identity. Validate one standalone GT4 and one GT3 model end to end. Preserve the correct orientation, normal, texture, inset, tyre, brake and glow per corner. Test GT2, GT3 and GT4 recipients, both sides and differing front/rear fit. Show a reason for an unavailable design. Avoid promising HD geometry from a high-resolution face.
3. Deduplicate only exact equivalents across all corners, visual LODs, material/texture data and finish. Keep each source alias, title and donor searchable. Index provenance and algorithm version, decode on demand and bound thumbnail/GPU caches. Keep content fingerprints separate from stable selection keys. A missing donor should display Original with a warning and retain the unresolved choice.
4. Only then implement owned purchases. `systems/game/src/garage/mod.rs:73–103` shows model ID and mutable fields, without a guaranteed unique owned-entry key. Bind a versioned visual choice to durable profile and owned-entry IDs with lifecycle-aware saves. Validate fit before spending. Test identical twins, rivals, trading, reorder, reset, failed saves, restart and removal. Avoid mapping by model or index. Defer charging if the retail path cannot guarantee atomic ownership and credit updates.