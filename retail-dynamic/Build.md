# Standalone GT Auto Rims · Windows retail 0.9.3

The source of truth is this repository. Use a fresh x64 PowerShell 7 session, Visual Studio 2022 Community C++ 14.44.35207, Windows SDK, Rust 1.92.0 MSVC, Python 3.10 and a clean OpenGTLegacy CC0 reference checkout at dae546d700e459fc0fb9b0e0d51baee0a1c46ec5. Set CARGO_HOME to a local registry containing the dependencies pinned by Standalone/Cargo.lock. The build is offline. Use a new output directory.

```powershell
.\retail-dynamic\Build.ps1 -Reference X:\src\OpenGTLegacy -Out X:\builds\rims
```

prepare.py combines the repo's existing assembly, stable design number table and runtime. Standalone/Donors.py specializes the title converters in the output tree. The generator reads the reference checkout without changing it. The compiler and renderer build together from Standalone/Cargo.in and Cargo.lock. package.py assembles the inner compatibility profile. Standalone/Distribute.py checks its hooks, shader and executable hashes and emits the single managed .gtmod plus SHA-256 under dist. The manager and a game executable are not build inputs.

The manager's trusted wheel-shop/3 handler is a required API dependency. It pins exactly the outer archive and the inner compatibility profile. A new binary or documentation revision may change either digest. Review both before authorizing another release. Preserve the existing distribution for previous users. No generic executable action is supported.

Keep Standalone/Notices aligned with the locked tree. To refresh Rust dependency licenses, in the generated donors directory write cargo tree --locked --offline --target x86_64-pc-windows-msvc -e normal,build --prefix none --no-dedupe sorted uniquely to deptree.txt and run notices.py with that directory as its argument. Retain the Rust standard-library licenses and CC0. Do not distribute the dependency tree, generated source, retail data, design caches or test assets.

For the four-corner regression, append Standalone/CheckFit.rs to a private copy of generated donors/render.rs named check.rs. Add a checkrim binary target with that path in the generated Cargo.toml and build it with the same dependencies. Put checkrim.exe next to game.exe in a disposable, enabled Rims fixture marked by a test-only file containing exactly `gt99-shop-proof`. Pass the content root and the hexadecimal design code for an installed 3D rim, then pipe one recipient ID per line. The RC2 run used `809d006c` with its reviewed catalogue. The check exercises both sides of a mismatched day/night body count. It also checks centre, ownership, draw facts, tyre clearance on linked metal, GT2 carrier and tread counts and unchanged specification, tuning and light tables. Keep the test binary out of the distribution.

Verify using a manager extracted without a bundled mod. Check a clean import and an upgrade Refresh, unchanged catalogue and purchase, and both sides of GT3 MR2 GT-S (J) fitted with the GT4 Audi R8 Race Car ’01 wheels. The exact matching menu model has 837 textured triangles on the front corner. Missing menu data falls back to the highest compatible native race record. Normal game.exe must work after closing the manager.
