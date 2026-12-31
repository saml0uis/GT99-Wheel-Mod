# Maintainer build • private review

Users only need the complete ZIP. For maintenance, keep all outputs and test installations outside both repositories. Never use a live installation or version-control any file from it.

1. Use the standalone GT99-Mod-Manager Windows build prerequisites in BUILD.md. In particular use Python with assertions, Rust 1.92.0 x64 MSVC, VS 2022 with MSVC 14.44.35207, the target's Rust copyright notice and populated Cargo caches. Run in a fresh PowerShell. Use the matching manager sources with Bridge.cs, Manager.cs and adapter support for Rims in tools/gt99-compat.
2. Use a matching locked OpenGTLegacy reference. The test used the existing source lab based on dae546d700e459fc0fb9b0e0d51baee0a1c46ec5. For this private workflow provide that build's debug library directory containing deps and build. It supplies ovol, cardb, title_gt3, title_gt4, serde_json, flate2 and native zstd. Keep one matching set of crate artifacts and the reference Cargo.lock. Only these libraries are used. This is a maintainer prerequisite until the rim compiler has a standalone Cargo manifest. No source-built game is shipped.
3. Supply a verified unmodified 0.9.3 executable as read-only verification input for the manager compatibility and evaluator generators. Use a fresh output path, for example

~~~powershell
.\Build.ps1 -Manager X:\dev\GT99-Mod-Manager -Reference X:\lab\reference -Libraries X:\lab\target\debug -Original X:\lab\test\game.exe -Out X:\builds\private-test
~~~

The script prepares the shared converter and assembly sources, links the compiler, creates the pinned private Rims package, generates the Events package and evaluator profile, builds the pinned adapter and manager and regenerates the dependency notices, manifest and allowlisted review ZIP. Only the resulting Rims ZIP and checksum belong in private review. Do not distribute the build directory.

The standalone manager's Release.ps1 alone does not package this extension. The normal manager still carries its own base assembly version. Check the Rims manifest, ZIP checksum and manager pairing. Do not exchange individual EXEs or packages between builds. A different toolchain, linker metadata, paths or reference artifacts can change the compiler hash, hence the manager and ZIP hashes as well. The private.2 archive was assembled from the separately verified compiler, adapter, compatibility packages and notices. A second clean-room build of the complete script was not run.

## Review boundaries

- The compiler is composed from retail-shop/forms.rs and stage.rs, retail-views/plates.rs and facts.rs and retail-rims/compiler.rs, with local import.rs, volumes.rs and Extra.asm. prepare.py checks the expected source fragments. Titles are read from the player's own OVol records at setup. retail-rims/numbers.py extends a digest list, which must never be sorted or regenerated after publication.
- Rims-0.9.3.gtmod contains original compiled shop instructions, a shader, the target checks and edit descriptions. It is only accepted by a matching manager and is not a native Library package. The private manager also includes its normal Events support, examples and numerical measurements.
- Rim-dependencies.txt supplements the manager's base dependency notices, including shared compression dependencies. The compiler links OpenGTLegacy code and third-party dependencies under their own terms. The previous manager's CC0 dedication does not itself settle separate wheel project rights, or rights in any game's content. Review licensing, paths, reproducibility and per-car fit refusal before considering a public build.
