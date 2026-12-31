# Gate 4 • GT4 rims in retail GT Auto

**Pass for an isolated visual experiment. Do not install this overlay on a normal game.** Stock Windows GT99 0.9.3 rendered the GT4 Prelude Type S '96 rim on the GT2 NSX Type R '92. Moving from Original to BB 001 on the native wheel sheet revealed it. Returning to Original restored the stock appearance in the same process. No purchase, save or executable change. No manager integration yet.

## What the player actually saw

The left tile is a test carrier. Retail still says BB 001, Silver, 2,000 Cr. and renders a packed texture as the thumbnail. This is neither a new named row nor a normal GT4 catalogue. The exposed purchase action belongs to the old GT2 wheel. **Do not confirm it.** The automated script presses only Right, Left and Escape after opening Wheels. There is no live manual install.

The raw 1600×900 screenshots are under the local Wheel-Lab folder `Retail4`. Compare these at identical simulation times. The camera keeps turning.

| File | Observation |
|---|---|
| original/turn.png | Untouched BB 001, native GT2 baseline |
| matched/original.png | Original selected on the staged recipient |
| matched/turn.png, matched/angle.png | Selected GT4 mesh and brake geometry |
| bare/turn.png | Same temporary wheel image with no extra geometry or lining change |
| matched/factory.png, matched/exit.png | Returned to Original and closed the sheet |
| restored/turn.png | After restoring all files and restarting, native BB 001 again |

The game was launched from the isolated game folder using its own game.exe, `--headless`, `--test-garage`, `--script`, `--quality low` and `--no-record`. Low disables the CRT filter in the native capture path. No save path was supplied. The native log identifies the GPU and confirms GT Auto, the current NSX, 10,000 Cr. and normal exit. This tests the actual renderer and menu through the scripted entry point. An ordinary unassisted desktop session and race mode were outside this test.

## Mechanism and constraints

- [preview.rs](preview.rs) is a maintainer-side OVol transformer. It reads installed records through the pinned OpenGTLegacy OVol crate. The host ID, donor ID and slot key are inputs. Only the known GT2 folded palette and the tested GT4 mesh/material layout are in scope. It refuses layouts it cannot interpret. The chosen IDs are test data in the capture recipe.
- The rendered donor is actual 3D GT4 geometry from draw role Rim, source 4, transformed to each native hub plane. Both face groups and the brake sprites come from the donor. Each rim has 88 triangles, 352 across four wheels. Measured recipient hub radii were 0.224854 m front and 0.235107 m rear, scales 1.008580 and 1.054574. Each depth fit reserves 1 mm behind the stock face. The original wheel records, centres, outer tyre and physics data stay in place.
- The stock menu sends a wheel code into a reload of the same car after a short settle. Its material path replaces just the top-left 48×48 texels on parts named hub. The proof adds meshes with their own initially transparent material. The experimental shop picture uses an intermediate alpha that passes their cutoff and falls below the original face's cutoff. Donor UVs sample a compact atlas in that space. The renderer still uses GT2 lighting and materials. This imposes substantial texture and shading loss versus the source build.
- The initial mesh-only control revealed GT2's grey inner closure. The final version keeps the factory inner tread's sampled palette for Original. It uses the same visibility switch on the inner strip to expose the donor's brake behind the spokes on selection. Outer rubber remains. This is static showroom geometry. No claim about brake animation, spinning or steering here.
- Three records changed in the isolated GT2 copy, in the recipient file and base.ovf, plus regenerated index.ovi. Native decode and round trip passed, with all other unpacked hashes checked across 17,911 keys. The staging directory is independent. The script copies the three temporary files into the disposable game while closed, waits for exit, then restores those files from the verified fixture. A forced interruption can leave **only the disposable copy** staged. Discard it and use a fresh output directory. Never move the generated assets into the repo.

### Evidence and controls

The earlier mesh-only run and its identical-picture control (mesh vs control) differed at the visible wheels while highlighted. This isolates the rim from both the picture and the later brake/lining work. In the final matched vs bare comparison the left menu pixels matched, while 4,138 and 3,924 pixels changed at the two wheel views. Car pixels were identical to stock before selection and after returning to Original. The complete frame matched on exit. All eight restored frames matched the stock frames exactly. All 1,266 content files and game.exe independently matched the clean disposable GT2 reference. No GTLS files appeared.

Retail executable SHA-256 `21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599`. The installed GT4 donor came from another local disposable content tree. The runtime test used the clean GT2 fixture. No title install or retail save was touched.

### Source landmarks

OpenGTLegacy `dae546d700e459fc0fb9b0e0d51baee0a1c46ec5`. See `systems/menu/src/gtauto/draw.rs:194–196`, `systems/menu/src/dealers/mod.rs:232–274` for selection and delayed reload, `systems/draw/src/convert/car.rs:35,89–103` for GT2 hub handling, `systems/draw/src/convert/conv/material.rs:119–128,284–301` and `systems/draw/src/wheels.rs:68–104` for the 48×48 overlay, `content/titles/gt2/src/draw/view.rs:392–405,769–789,832–848` for tread layers. Car and TexSet require the full block codec. The compact metadata encoder alone does not serialize their vertex and texture blocks.

## Reproduce privately

Use the existing offline Rust 1.92 MSVC lab build of ovol and zstd, or compile ovol in a disposable pinned snapshot. Set $deps to its target/debug/deps and $native to the directory containing zstd.lib. Choose a new absolute scratch path without spaces, a verified clean disposable GT2 fixture with game.exe and content/game and content/gt2 only, and the GT4 inner volume path ending in content/gt4/gt4. Capture.ps1 consolidates the tested steps for maintainers. Do not use it as a player tool.

```powershell
$ovol = (Get-ChildItem "$deps/libovol-*.rlib" | Sort-Object Length -Descending | Select-Object -First 1).FullName
rustc --edition 2024 -L "dependency=$deps" -L "native=$native" --extern "ovol=$ovol" .\retail-preview\preview.rs -o "$tools\preview.exe"
.\retail-preview\Capture.ps1 -StockFixture $stock -DonorVolume $gt4 -Tool "$tools\preview.exe" -Output $newLab
python -B .\retail-preview\check.py $newLab $stock
```

The read-only verifier uses Pillow for pixel comparison. [probe.rs](probe.rs) inspects donor and host structures independently. The working lab used equivalent individual commands. No second full run of the consolidated harness was made.

## Retail decision

This proves retail can draw and switch the adapted mesh via data. It does **not** establish a general rendering or plugin ABI. The borrowed slot is global across that GT2 volume and the recipient record is model-wide. Other selections may bleed into the added layers or lose an inner surface. The original slot label, icon and pricing would be misleading in a real installation. The peak fixture uses two independent disposable content trees for verification. Neither belongs in a release.

The next technical question is per-selection isolation. Test two independent wheel choices while preserving the genuine BB slot, all other wheel images, and an unmodified twin. A manager-controlled per-preview car input with a separate design key and native cache invalidation is preferable to persistent OVF edits. Stop if retail cannot scope the asset and the panel together. Only then consider the [manager feature matrix and safe careers](../retail-audit/README.md). No Events coexistence, purchase, persistence or package claim here.
