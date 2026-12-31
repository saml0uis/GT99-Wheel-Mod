# Renderer and catalogue

[Installation](../README.md) · [Build](Build.md) · [Release notes](../RELEASE.md)

The build composes the shop, design IDs, catalogue reader, rim geometry and visual tyre renderer. The assembler and generator use the source fragments in retail-shop, retail-views, retail-rims and retail-imported. The runtime selects installed records by title and identity. It keeps purchases tied to stable design numbers. Preserve the number table when adding new designs.

Only the .gtmod and checksum are release downloads. The manager handles installation and verification separately.
