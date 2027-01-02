# GT Auto Rims 0.2.0-rc.2

[Standalone package](Release/GT99-Rims-0.2.0-rc.2.gtmod) · [Package SHA-256](Release/GT99-Rims-0.2.0-rc.2.gtmod.sha256) · [ZIP](Release/GT99-Rims-0.2.0-rc.2.zip) · [ZIP SHA-256](Release/GT99-Rims-0.2.0-rc.2.zip.sha256)

Use **Manager 0.3.0-rc.6**, Windows x64 retail 0.9.3 and installed GT2 content. Close GT99, back up your career and cosmetic folders, then import the intact .gtmod. Refresh RC1 in place. Use Enable for a new installation. Wings RC1 and Diffusers RC4 remain optional.

The Wheels tile and purchases now use the same wheel geometry test for classic and imported cars. The purchase also prepares the actual design on the recipient before charging. Both lighting sets share the same corner indices when a wing or bumper adds draw items to one set. The mod stages the fit until both sets pass.

**Removing Rims** — Select Original on cars with expanded wheels before disabling Rims or restoring the stock game. A missing DbWheel row can prevent a drive. Re-enable Rims to recover the saved design or select Original. No save editing is needed.

### RC2 checks

- The previous classic shop refused eight BMWs whose wheels passed geometry checks. Of 1,110 native GT2 records, 1,108 accepted the M3 GTR ’03 set with each of five body layouts. The two invalid hub planes stayed blocked. This was an automated check of the records.
- In a disposable retail career, the 323ti Compact previewed rims with 1,360 Cr. and kept its stock fit. Cancel kept 8,906,000 Cr. One confirmed purchase left 8,904,000 Cr. The 44 wheel parts survived a night restart. Original restored 28 for free. The classic BB 004 also worked.
- On a GT4 Volvo 240 GLT Estate, a wing and an M3 GTR ’03 set previously produced an extra night rim. The fixed run showed 21 draw items, down from 22. Checked both steering directions, reverse, daylight, rear 07 and changes between the ’01 race set and ’03 road set. Only representative routes and cameras were driven.

## Earlier release 0.2.0-rc.1

First standalone release candidate for GT99 Mod Manager 0.3.0-rc.1 on Windows retail 0.9.3. The .gtmod is a separate download from the manager ZIP. The file includes the catalogue compiler, renderer, versioned profile, metadata and notices. The manager accepts only the reviewed archive digest.

The renderer carries forward the showroom-first selection and generation-matched visual tyres tested on both sides of the GT3 MR2 with GT4 Audi R8 wheels. GT1 and GT2 designs retain their original faces. Installed editions determine availability. Coverage is representative and does not include every vehicle, rim, camera or lighting combination.

[Install or upgrade](README.md) · [Build details](retail-dynamic/Build.md)

### RC1 upgrade check

The RC manager imported this package over an active standalone private.6 installation. Refresh kept all eight catalogue files unchanged. A disposable GT3 MR2 career retained its saved wheel selection and credit balance. Three wheel-shop views matched the previous verified build byte for byte. The RC check did not repeat all track and lighting combinations.

### RC1 download verification

`GT99-Rims-0.2.0-rc.1.gtmod`

SHA-256 `c15d1d9a31eea55863b03b5941cbc4bfa84875aa1160dbdcf5a85b40809cf1ab`

### Manager 0.3.0-rc.2

This repository retains the original reviewed 0.2.0-rc.1 archive byte for byte. The newer Manager supports an independent Wings package and can disable a verified active Rims layer even if the stored archive has gone missing. Import the intact package again for upgrades or refresh. Run `python -B tools/Wrap.py path/to/GT99-Rims-0.2.0-rc.1.gtmod` in a new output folder to make the optional ZIP.
