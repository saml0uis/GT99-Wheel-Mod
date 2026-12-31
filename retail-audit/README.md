# GT Auto wheels on retail Windows 0.9.3

**Gate 3 • read-only investigation.** Proceed to a disposable interface experiment only. No retail wheel patch is ready. Keep [the working source build](../owned/README.md) as the visual and ownership reference. Leave the current Mod Manager and retail careers alone.

## Decision

The existing stock shop can buy a GT2 picture on an eligible GT2 car. A native car mod can change one model's appearance. Neither provides a cross-title catalogue, a mesh fitted to a particular owned car, or its sale and restoration. Event support supplies event data to the game. It has no wheel rendering or garage interface.

For existing releases, investigate **one prebuilt, version-pinned wheel module behind a manager-reviewed compatibility package**, conditional on proving a small safe host interface. The module would read local content, select and fit visuals. The game must still own input, rendering, vehicle pose and the career transaction. Require explicit consent once. Preserve normal game.exe launch. No separate player, compiler, Python, extraction cache or redistributed game executable. If the necessary host calls cannot be isolated without relying on unstable Rust internals, stop. The realistic full-feature path then is an upstream source integration or an explicitly separate prebuilt edition, a different distribution decision. A sidecar application alone cannot make the existing game draw these wheels.

## What was actually checked

Reference source is OpenGTLegacy `dae546d700e459fc0fb9b0e0d51baee0a1c46ec5`. Its local history shows an initial commit, with no matching retail build tag. All references below are source landmarks, **not verified retail function locations**. The standalone GT99-Mod-Manager README identifies 0.1.0-rc.2. Its local working tree has no HEAD to pin. The audit copies the hashes from its checked files.

| Image | Bytes | SHA-256 | Read-only result |
|---|---:|---|---|
| Windows 0.9.3 | 57,074,688 | `21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599` | Full installation in the 0.9.2-named folder and disposable base agree |
| GT99LAB RC8/9 | 57,231,872 | `da07fb1e3885b6ce2d7cc4673a23c5380858280d7e209c559dcbc5108aa35d73` | Existing clean-test folder now has this patch. Backup, receipt and reader matched |
| Manager Events 1.0 | 57,212,928 | `bbe85e6d3f8ad5c840e618f5d1a484aea6bbfde85f355711d810f02091f1741c` | Earlier disposable fixture named Stock is actually patched. Backup, receipt and reader matched |
| Manager Events 1.1 | 57,213,440 | `c5809cd67deecc6734ea6511f76edf4ebd9979dadaba75f7b636dd8ade9c36d7` | Reproduced digest only. The existing incomplete test fixture has these exact bytes and failed the reader check |

- The three valid folders also matched the manager's two mandatory core files. No assumptions about GT2/3/4 title indexes. Inventory installed donor volumes independently, recheck selected records and preserve unresolved keys. Do not require GT2 merely because the Events backend does. Actual GT3/4-only career accessibility still needs a separate test.
- The pinned 141,480-byte Events 1.1 package has 36 disjoint ranges covering 357 bytes and 138,752 appended bytes. Hashed the declared stream against the stock fixture without producing an image. A separate 18-byte bad executable was refused. No installs, recovery actions or game launches took place.
- Stock has nine PE sections, no export table and no PE debug directory. The three event variants add .rival, .events and .reader. Metadata space remaining in those images is three section records by header size alone. This is no assurance of alignment, runtime compatibility or safe placement. The 68,231,680-byte lab MSVC build has five sections and debug metadata. The source toolchain lists Rust 1.92 with a Windows GNU target. The retail compiler and Rust type layout were not positively established. Neither offsets nor Rust objects from the lab can be transplanted.
- Retail contains wheel shop, save, race renderer and mod parser source-path fragments plus the original wheel captions. This corroborates the subsystem match only. No public wheel API was found. No retail draw bridge, host call or ABI was exercised.

## Integration surfaces to prove

Source paths are relative to OpenGTLegacy. Keep the boundaries as narrow as possible.

| Surface | Source evidence | Necessary contract |
|---|---|---|
| Stock packaging | `content/modfile/src/manifest.rs:35–58`, `edit.rs:362–390` | Native mod.txt items are Car and Track. Preserve this path. A compatibility .gtmod requires the manager. Never load executable content from arbitrary mods. |
| Eligibility, catalogue and confirmation | `systems/game/src/garage/gtauto.rs:399,621–631,666,1357`, `garage/wheels.rs:60–70,104–126`, `systems/menu/src/gtauto/{mod.rs:371–398,wheels.rs:79–184,draw.rs:194–195}` | Expose the tile on supported cars. Resolve catalogue tokens on demand. Handle filtering, preview, cancel, confirm and reset. Recheck recipient, credits, design and preview success at checkout. |
| Native GT2 | `systems/physics/profiles/classic/cardb/src/wheels.rs:13,73–109`, `systems/draw/src/wheels.rs:17–25,68–99` | Preserve eligible native sales, 2,000 Cr., free reset, unsold rows, variant/inset bits and racing-body logic. A 48×48 picture and setup word cannot identify a GT4 mesh. Never repurpose setup or tuning bits. |
| Turntable | `systems/menu/src/dealers/mod.rs:232–236,274`, `systems/draw/src/convert.rs:27–48`, `convert/car.rs:22`, `convert/conv/material.rs:119–128,284–301` | Resolve body, trim and paint on the correct render thread. Stage complete four-corner replacement, texture/material upload and resource release. Key cache by host body, variant, source revision and wheel. On failure keep the whole original. |
| Race | `systems/game/src/snapshot.rs:168,458–465`, `race_draw.rs:133,246–305,686–708,1048–1061,1096–1100` | Bind once to the active player entry and actual body, separate from cached field cars. Use the car's native pose and axle envelope. Rotor spins. Caliper follows steering, camber and travel. No physics changes. Invalidate on scene, car or graphics-resource change. |
| Ownership | `systems/game/src/garage/{mod.rs:73–100,169–198,buy.rs:28,sell.rs:99–108,careers.rs:293–319}`, `events/{settle.rs:121,license.rs:283}` | Observe all births, imports, sales, copies and changes of career. Use a profile namespace plus never-reused entry serial. Display sort or a list index cannot identify identical twins. |
| Persistence | `systems/game/src/garage/file.rs:8–21,85–89,108,156–195,660–780,804–829`, `garage/mod.rs:620–639`, `systems/game/src/lib.rs:1961,2014–2038`, `engine/storage/src/lib.rs:221–242` | Capture load, every encoder, backup recovery and successful replacement. The writer can run asynchronously. Save and charge once, or keep the previous in-memory and durable state. |

### Smallest useful interface

Use a versioned C-compatible boundary with bounded buffers, fixed-width values, opaque resource handles and explicit lifetime and thread rules. Keep allocation and destruction on the same side. No Rust Vec, String, enum layouts, renderer trait objects, raw garage pointers or unwinding across the boundary. A prebuilt decoder can prepare wheel-local geometry and material descriptions. The host must prove it can submit and remove them through both native renderers. Crossing those two renderer boundaries and tracking every durable ownership mutation are the high-risk costs. Menu labels alone prove neither.

## Save safety is a release gate

The reference reader understands GTLS up to v17. It checks CRC, rejects newer versions and extra bytes inside GARG, can move a refused career aside and can fall back to an older backup. Its encoder rebuilds known chunks. **Never expose Gate 2's v18 career to retail**, even temporarily. Removing an executable patch does not repair a newer save or undo credit deductions.

1. First use a dedicated empty lab save root. A retail preview must have no financial or persistence path. Keep the native GT2 setup and all progression bytes under the game's control.
2. For eventual paid cross-title fits, first test a separate optional versioned wheel chunk inside a stock-format disposable career, leaving GARG and the header version unchanged and recomputing the outer CRC. Source skips unknown tags but will drop them on vanilla rewrite. Prove real stock and Events can open, save, reload and recover the backup without a warning, reset or progress loss **before** considering this method. Keep all unknown unrelated data intact. If it fails, stay in explicitly isolated profiles.
3. A proposed chunk holds profile ID, next serial, ordered per-entry IDs, verified base-record binding, visual keys and a revision. The row order is valid only as part of that exact saved snapshot. Carry the identity through observed mutations in memory. A copied career needs a fresh namespace. An absent, stale, duplicated or ambiguous map must never be reconstructed by body, slot or similarity. Factory visuals and explicit recovery only. Preserve missing donor choices. A stale map is different from a temporarily missing asset.
4. Build a complete candidate with native credit change and visual choice together. Drain pending writes, check the previous file, validate round trip, sync and atomically replace through the native backup path. Publish once on success. Refuse on stale context, shortage, save conflict or missing render acknowledgement. No independent wallet write. A sidecar can archive a verified checkpoint but cannot infer a sale and rebuy of identical cars between two observations.
5. Before removal, offer to archive each managed career and export its latest vanilla-readable state with logged consent. Preserve money, event history, all non-wheel data and a matching backup. Never roll back an entire career to refund a set. Warn that subsequent vanilla saves could discard the optional visual map. No automatic rebind from an older archive after further vanilla play. If the user requires lossless round trips through unmodified play, keep separate saves or obtain native engine support.

## Manager composition and restore

The current manager recognises only the four hashes above and reduces state to a Boolean. Any wheel-only build would be rejected today. Treat feature sets as explicitly reviewed outputs, built from **one verified original**.

| Requested state | Required behaviour |
|---|---|
| Stock | Exact original. No reader or module required. Preserve user content and progress. |
| Events | Existing verified Events 1.1 image and matching reader/receipt. Preserve the event ledger and YAML/JSON. |
| Wheels | Future independently verified wheel image and module. No event reader or event-specific settings checks. |
| Events + Wheels | Future separately built and tested combined image with both dependencies and one receipt. Removing one feature regenerates the other from stock. No chained patching. |

- Update the typed state, diagnostics and settings preconditions across manager backend `tools/gt99-compat/src/main.rs:19–21,78–132,283–354`, `compatibility.rs:5–83,84–104,124–217`, `content.rs:541–546`, `worker.rs:144–149` and frontend `manager/Bridge.cs:10,60`. Content measurement always uses verified original bytes. The current reader extractor assumes a particular section order. Its startup layout and process-local session need explicit combined-image checks. See `compatibility/native/installed.asm` and `compatibility/reader/Install.cs:13–15,79–86,121–128`.
- Preserve `EVENTS/GT99LAB/game.093.original` where present, the current reader, legacy receipts and progress-ids.txt. Keep wheel receipts scoped separately. A first wheel-only install should use a neutral manager backup location, with one canonical verified stock hash. The Events reader still expects its original path. Materialise the same verified base there when required. Never create a partial Events installation that breaks its ledger precondition. Older managers must refuse unknown outputs. Restore through the matching newer manager before downgrading.
- For RC8/9 or Events 1.0, validate original, receipt and reader. Explicitly migrate through verified stock to current Events before offering composition. Never silently upgrade or overwrite a damaged support folder. Offer repair of exact missing support only from a verified package, or guided restore. Reject unknown versions, altered images and paths with links. Changing artwork, donors or language must not select an executable profile.
- Require a pinned manifest and payload digest, exact original and output hashes, feature dependencies, supported host/bridge revisions and no overlapping edits. Only maintainer-reviewed output profiles. Never trust a wheel mod to supply executable code. While closed, take the shared install lock, check disk and state, stage versioned support and recovery journal, verify, recheck for running game and changes, replace locally and verify again. Crash recovery recognises only old or approved new states. Remove only matching manager-owned files when no longer referenced. Do not auto-edit saves during install or restore.

## Scale and next decision

Measured local metadata is 400,886 bytes for 3,757 candidates. Gate 1 and 2 development executables were 68,030,976 and 68,231,680 bytes. Their 200,704-byte difference excludes the catalogue and most of the renderer already present at Gate 1. It cannot size a separate decoder. For planning allow **5–25 MiB installed** for a stripped native module with title readers, plus measured metadata, subject to a real link and size check. No game asset copy. First install needs at least two additional ~54.5 MiB image-sized files for backup and staging, plus dependencies, recovery headroom and any separately approved save backup. Compute actual free space at review. This is a substantial native integration with multiple high-risk milestones.

1. **Next approval requested for a throwaway preview probe only.** Compare a symbol-bearing matching-target reference with stock behaviour on an isolated copy. Establish whether the native turntable can accept and release one reversible, uncharged four-corner fit using local data, return to factory on cancel, and survive car changes. No saves. Stop if this requires sharing compiler-private layouts without a defensible boundary.
2. **High risk.** Independently prove normal game launch and race scene changes with one GT2 and one later recipient, same-model AI, matched caliper motion, no leaks and equal simulation controls. Check stock and Events separately. No purchase UI yet.
3. **High risk.** Test a throwaway save round trip with unmodified stock first. Then prove identity, twin sale/rebuy, rewards, imports, copy, backup, cancellation and failed-write recovery. Only then expose paid checkout on disposable careers.
4. **Release gate.** Build a four-state manager matrix including old patch upgrade and interrupted install recovery. Verify event progression, exact restore, reader integrity, save export and cold/warm footprint. Retest the original user journey from the installed game. No retail distribution approval follows from this audit.

## Repeat the checks

Run from the wheel repo with local variables pointing at trusted copies. The script reads only explicit inputs, selected executable support files and two core game files. It never invokes the manager, starts the game or opens careers. It is a maintainer diagnostic.

```powershell
python -B retail-audit/audit.py $stockDir $legacyDir $events10Dir --events "$stockDir/game.exe" $events11Package --lab $gate2Exe
python -B retail-audit/audit.py $damagedFixture
```

The second command should refuse. The pinned package check consumes the declared changes solely to hash the predicted stream. It writes no image. This does not test startup, source-to-binary equivalence, graphics integration or retail save handling.
