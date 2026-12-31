# GT Auto Rims • 0.2.0-private.2

[Player instructions](Preview.md) · [Maintainer build](Build.md) · [Previous GT2 checkpoint](../retail-rims/README.md)

Private review only, Windows retail 0.9.3, default content paths. No replacement game distribution. The manager pairs the approved Rims-0.9.3.gtmod with a specific local compiler and checks the exact executable and backup. See GT99-Mod-Manager/tools/gt99-compat/src/rims.rs and manager/Manager.cs. Keep private.1 paired with its previous binaries for removal.

## Retail boundary

- Retail without GT2 returned “the parts shop needs a GT2 install” and identified missing D61 gt2-classic on a GT3-only control. This requirement is separate from the generation of the car. GT2 Classic provides the shop inventory and pricing.
- Extra.asm extends the shop's availability, list, charge, owned appearance and race appearance paths. The compiler records exact compatible IDs, checked before sale. Existing GT2 cars stay on the normal GT2 fitting path. The first fit on another generation uses its own native setup. A subsequent fit replaces only the four-byte wheel field, preserving the other 128 bytes. The native garage still owns the transaction, current car and save. The setup rebuild hook retains the cosmetic word. There is no profile-global model edit, custom career format or transfer of donor tune data.
- The wheel choice in the drive request is read after the original car is constructed. Rendering with a hub can resolve auxiliary Car and TexSet subkey 1 on an accepted car. Stock data and physical construction continue to use subkey 0. import.rs adapts the outer fan of a GT1 wheel with a visual radius of 73% of its outer radius. GT3 and GT4 retain the tyre and use the recipient rim's scale and corner poses. GT4 needs a passing-alpha mesh state to avoid an opaque disc. The rim surface sits at the outer face, which changes the reported visual plane. The tyre radius, width and physical setup are separate. Reduced geometry, approximate brake partition and source groups have the same limits as [the earlier renderer](../retail-shop/README.md).
- volumes.rs prepares one auxiliary gtl volume per installed title. Rims refuses occupied slots. Installer and removal compare generated file digests, journal previous volumes and select rollback or completion by the actual executable digest. The manager stages data on the same volume, with no writable links. See the matching manager for stamp and refresh logic. Use the manager after adding content. Running game.exe alone cannot refresh a catalogue. The snapshot treats the index's size and write time as a change signal, never the saved design number.

## Measured on a disposable mixed retail installation

The local catalogue offered 3,576 designs plus Original. GT1 contributed 265, GT2 1,069 including 180 original products, GT3 564 and GT4 1,678. The latter two contribute 2,242 3D designs. Only known portable numbers are issued. These are counts on one installation.

| Title | Accepted car records | Paid fit and independent startup | Front tyre radius × width in metres, stock and fitted |
|---|---:|---|---|
| GT1 | 218 / 384 | Mazda Demio Aspec, gt1-car-002 | 0.2825 × 0.1748 |
| GT2 | 1108 / 1110 | NSX Type R ’92, gt2-hnsrn, existing purchase reopened | See the previous checkpoint |
| GT3 | 270 / 273 | Aston Martin V8 Vantage ’97, gt3-am0006 | 0.3567 × 0.2849 |
| GT4 | 797 / 807 | Peugeot 905 Race Car ’92, gt4-peug0014 | 0.3132 × 0.3250 |

The 2,393 accepted records include variants and are not a count of distinct garage models. Some GT1 records lack mass. Other rejections include missing or incompatible geometry. Exact preflight cannot prove all combinations look good.

Native GT Auto scripts used logical controller actions for a GT4 Acura CL 3.2 Type-S ’01 design. Each new purchase cost 2,000 Cr. After a fresh game.exe process, the saved balances were 8,000 and the owned-car drive requests retained the selection. For each of the three added titles the complete state dump body line after the same short throttle script matched the corresponding factory control. The Vantage also passed with a separate GT3 Acura Integra Type R design. An identical second Vantage had Original after switching and after selling the fitted first car. Resetting a separate copy cost 0 Cr. No physical controller or complete combination, upgrade, lighting, replay, AI or crash-recovery matrix was tested. Earlier GT2-only RM and cache checks remain separate evidence.

Local evidence in Wheel-Lab/Rims/Next, excluded from version control and the ZIP. private1, private3, private4 contain GT Auto paid.png and their corresponding *run folders hold the normal camera and state dumps. oem1a, std3, oem4a are the factory controls. fit1a, side3 and fit4c show earlier diagnostic side views on retail with a camera-only test adjustment. The shipping package has no camera adjustment. other3, sold3 and free3 are the twin, sale and reset controls. reopen2 and reopen4 verify the selected design after switching from combined support to Rims alone. otherDesign is the second Vantage design.

## Install, removal and cost

The combined install recognized Events 1.1 and its reader reported four active events with 27 fitted rivals. The first executable switch met a transient Windows access error and rolled back the volumes with Events intact. Retrying succeeded. The final installer retries sharing/access errors for a bounded interval, rechecking the old and new images, and cleans a verified failed candidate. The GUI rejected a mismatched development adapter as expected. The final matching manager removed Rims to Events 1.1, restored the exact original, and installed Rims alone. The extracted ZIP verified its manifest and removed Rims alone back to stock. No intervention on any original installation. No deliberate file lock or power-loss fault injection on the final build.

| Item | Bytes |
|---|---:|
| Private ZIP / extracted | 4,695,566 / 13,739,546 |
| GT1 / GT2 generated volume | 9,288,794 / 60,815,632 |
| GT3 / GT4 generated volume | 62,230,282 / 176,030,394 |
| All four generated volumes | 308,365,102 |
| Rebuildable compressed cache | 25,698,465 |
| Active executable, Rims / combined | 105,948,160 / 106,086,912 |
| Verified Rims backup, vanilla / Events | 57,074,688 / 57,213,440 |

Events keeps its own original backup. Historical backups can remain. The old separate 626,656,975-byte GT2 tree is no longer required. A refresh may temporarily need another ~415 MB for the staged volumes and candidate image, estimated from measured sizes excluding filesystem overhead. Allow 2 GB free. Standalone preparation with warm design caches took 48.18 s including GUI checks. Cold acquisition was not retimed on this build. Earlier converter runs took several minutes. The mixed cold catalogue was reused. Removing Rims clears only the managed volumes and restores the previous executable. Backups, receipts and compressed cache remain.

Retail original SHA-256 21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599. Events 1.1 c5809cd67deecc6734ea6511f76edf4ebd9979dadaba75f7b636dd8ade9c36d7. Rims package 1431b5185f6341960cb354544cdd311599a7530f30d2d367b1a6ff8c751e7a9d. ZIP 920e55530758c76953860208df4c8267d38133ce2db63d5a4d29ce512e1037c9.