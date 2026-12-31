# GT Auto Rims • 0.2.0-private.1

**Private Windows 0.9.3 preview for compatible GT2 cars. Hold the all-car release.** See [review steps](Preview.md). Use disposable installations, separate careers and default content folders. None of the test installations, careers, generated files or retail binaries belong in version control.

## Scope and the remaining blocker

The mixed installation displayed 3,576 designs plus Original. GT1 contributed 265, GT2 1,069 including 180 original products, GT3 564 and GT4 1,678. GT3/4 use 2,242 actual four-corner models and small thumbnail pictures. GT1/2 use textured faces. The existing [shop proof](../retail-shop/README.md) describes the 267 rejected models, per-corner geometry, rotor/caliper partition and limits of the slope approximation. No performance tuning is involved. Only GT2 cars with the existing shop path are candidates. Avoid gt2-a26ss and gt2-gtprz, which failed the earlier visual preparation check. A per-car refusal before charging on failed visual preparation is still needed.

After exact restoration, a headless retail control invoked the same native purchase action, `garage part wheel bb001--s`, on fresh individual careers.

| Owned car | Retail response |
|---|---|
| gt2-hnsrn | fitted for 2,000 Cr and saved |
| gt1-car-000 | That wheel is not offered for this car. This record also lacked a mass value. |
| gt3-am0006 | That wheel is not offered for this car. |
| gt4-peug0014 | That wheel is not offered for this car. |

The combined preview also showed the ordinary parts page on the GT3 Aston Martin. The reference source at OpenGTLegacy dae546d illustrates three separate boundaries in systems/game/src. garage/wheels.rs lines 16, 60 and 104–128 guard display, offer and payment with gt2_code and go through a real GT2 setup and fitting operation. race.rs lines 2013–2037 evaluates an imported car's own setup and passes no fitted wheel. The GT2 draw adapter in systems/draw/src/convert/car.rs uses the named hub. Other cars can have integral faces or multiple model parts.

Before opening any of those menus, prove an independent visual attachment on one imported car in the shop and race, using the real corner poses with original setup bytes. Test a second identical car and AI first. Then prove a per-owned-car visual selection and charge in one native save transaction that survives sell/reorder, restores and removal. Do not spoof a GT2 car code, borrow an equipment setting, edit a model globally or load the source lab's v18 save. A verified retail boundary for these operations is still absent. This is the blocker to approving a universal shop.

## Manager integration

The matching manager has a Rims action. The package is pinned by the adapter, which is pinned by the GUI. The package in turn pins the local compiler. The archive contains a manifest, the assembled shop code and shader. The compiler reads installed OVol records. No compiled retail image or installed car assets accompany the preview.

- Base image verification accepts stock 21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599 and Events 1.1 c5809cd67deecc6734ea6511f76edf4ebd9979dadaba75f7b636dd8ade9c36d7. Enable Events first to use both. Keep the matching receipt, backups and reader. Rims removal restores its predecessor. Restore original then removes Events.
- Manager scan and Play compare the presence, length and last write time of each installed content/gtN/gtN/index.ovi and the GT2 meta index. GT2 is required. The same check runs before switching to a newly generated set. Reopen the manager after content changes. External direct game starts use the last successful set. Manual edits preserving stamp and length are outside this mechanism. Content installation through the running game while the modified set is active is unsupported.
- An exclusive manager lock, separate inactive folder, managed tree digest list, verified previous image, preflight check and atomic file switch protect the installed data. All GT2 records and shop definitions are staged in their own tree. There are no writable hard links. Do not clean an active road directory. A process kill at a transaction boundary can strand staging data. No forced interruption campaign has been performed.
- numbers.txt is append-only. Entries are digests of identities, independent of sort order and timestamps. The first 180 native items are untouched. An absent design keeps its reserved number and its stored choice. Returning the source makes it visible again. New fingerprints need an explicit registry update using numbers.py. Never reuse or reorder numbers. This is portability across supported installs running the same mapping. It does not cover arbitrary new imports.
- Cache misses decode each changed title once. Deduplicating separate pixel and vertex slices shrank the local geometry from 117,657,600 to 45,917,496 bytes. The game uploads selected geometry on demand. Complete per-title decoding at setup was retained to validate all corners and avoid a separate runtime process.

## Checks and local evidence

The evidence directory is Wheel-Lab/Rims, outside the repositories. Hidden WinForms checks used the real GUI handlers and their confirmation dialogs. The actual retail process used separate careers with scripted native controller actions. No physical controller was tested.

| Check | Observed |
|---|---|
| Manager | Confirmation cancel, clean GT2 Rims, stock and Events on mixed GT1–4, Rims over Events, refresh and removal. GUI screenshots in proof/rimon-rims-yes.png and proof/rimauto-done.png. |
| Direct launch | Normal no-argument retail boot with Touring Cup active, three events and 22 fitted opponents. This early test preceded a correction to mirror the GT2 meta definitions. After correction the actual purchases and races ran via game.exe with headless capture, normal mounted paths and no manager process required. |
| Stable purchase | proof/ready4/ask.png and proof/returned/original.png. Two identical NSXs. GT4 Peugeot 905 cost 2,000 Cr from 10,000. Wheel bytes 7402bd80 on one car, 00000000 on the other. The GT2-only test reported missing wheel 0x80bd0074, kept the purchase and drew factory wheels. The same career on mixed content showed On the car and 8,000 Cr again. |
| Race | proof/twinrun/road.png, proof/samestock/road.png. Same race with five NSX opponents and the other owned twin as control. Matching field and motion samples, matching visible frames at start and 35 mph. The chase camera conceals the player's rims. This supports visible AI isolation, not an exhaustive physics comparison. |
| Racing modification | proof/rmreal/preview.png and proof/rmstart/race.png. Native 82,000 Cr body purchase on gt2-n2pvn → gt2-n2pvr followed by a 2,000 Cr set. Reloaded field 68019980 vs standard 68029980 preserves distinct spacing. Race started with 1,916,000 Cr from 2,000,000 Cr. |
| Refresh | With the generated cache set aside, adding GT1 to the GT2 copy triggered a rebuild on opening the manager. The existing native purchase was retained. A separate cold rebuild on the mixed installation without Events regenerated all four title caches byte-for-byte. The 905 stayed fitted after loading the existing career at 8,000 Cr. proof/cleared/original.png matched proof/returned/original.png byte-for-byte (SHA-256 c5e15195846f0536bb29f8e59e55550ad1878c3eed33b42f90fc7a25190b4d34). |
| Removal | Combined → Events exactly, then Events → stock exactly. Rims-only → stock exactly. Both final game.exe hashes matched 21b71d34…a599. No career refund or save rewrite during removal. |

### Costs in bytes

| Item | Mixed test | Clean GT2 test |
|---|---:|---:|
| Rebuildable compressed cache | 25,698,465 | 1,713,176 |
| Separate active GT2 volume and metadata | 626,656,975 | 580,004,191 |
| Patched game.exe total | 105,931,776 | 57,760,256 |
| Rims backup | 57,213,440 (Events) | 57,074,688 (stock) |
| Events backup in its own folder | 57,074,688 | 0 |

The mixed RIMS directory occupied 709,569,493 bytes including its backup. During refresh allow another 733 MB for the new tree and candidate executable. That is an estimate from simultaneous file sizes, not a sampled peak. Allow 2 GB free. Removal clears the managed active tree and retains backups, cache and receipts.

A cold GUI installation with all four titles on the mixed copy took 275.71 seconds including staging under concurrent build load. Single-title samples were 0.39 s GT1, 7.30 s clean or 17.67 s expanded GT2, 17.77 s GT3, 109.57 s GT4. The GT1 plus GT2 refresh including restaging took 68 s. At 1440×810 low in headless mode the first shop frame took 262 ms, the first 905 frame 254 ms and a subsequent fitted frame 2.3 ms. A fresh session opening the fitted car took 415 ms. These are frame-build measurements, not interactive input latency.

### Maintainer notes

See Build.md. The private review ZIP was 4,674,484 bytes, 13,674,311 unpacked. SHA-256 c0c420e9f8cd93a843af5353b3621c2d5ee525a8206d7c0d3b2c11d09dc2d8e5. Keep private pending the compatibility and provenance reviews.
