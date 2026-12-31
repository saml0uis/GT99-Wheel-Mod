# Why grey showed through the spokes

The GT2 NSX tyre itself closes the opening. In a front-right free-drive capture, just its tread draws the entire grey centre even with all hub, brake and body items absent. The bare GT4 Prelude and Peugeot rims show the road through the openings. The NSX body alone has a dark empty arch. These isolation tests rule out a solid face texture or missing alpha on the donor spokes.

The GT2 importer produces the inner tread with the car palette's tread colour and separate black outside faces. See `content/titles/gt2/src/draw/view.rs:775–790,832–848` and `draw/view/tests.rs:61–105`. Its original hub picture covers most of this surface. GT4 uses an open tyre, rim and separate textured brake parts. Both GT4 cars were driven through the stock renderer in the same test build. Hiding only their brakes revealed a dark cavity. The white polygon at the right centre of the 905 and its white lip appear on the isolated rim itself and on the stock GT4 donor. Neither originates in the GT2 tread.

## Reproduction

Use the build from README. For donor stock controls the disposable GT2 volume also needs `gt2-h2mpn` and `gt2-t2g9r` as the game's free-drive references. Supply an independent GT4 install in test content. The diagnostic `RIM_LAYER` switch is read only at draw time. Use `rim-right` with `rim`, `tire`, `body`, `no-brake` or `brake`. Clear this switch for normal renders. For native donor controls use the donor ID directly in a copy of drive.txt with RIM_TARGET unset.

```powershell
$env:RIM_MATCH = '1'
$env:RIM_CLEAR = '1'
python .\compare.py $play $gt4 "$lab\prelude" gt4-hond0001 rim-right
python .\compare.py $play $gt4 "$lab\peugeot" gt4-peug0014 rim-right
```

With RIM_MATCH absent the original rim-only experiment is retained. In matched mode each verified corner maps the genuine slot 4 rim, tyre and brake draw items into the GT2 hub, tread and outside-tread positions. The old tread pair is replaced only when a complete assembly is ready. Original bounds are retained for physical fit. A shared radial scale preserves each donor's design ratio of rim to tyre, including its tyre opening. A separate axial scale matches wheel width. Race rescaling uses the recipient's current tyre envelope on all layers. The rendered rim diameter can therefore differ from the recipient's flat hub picture. No donor suspension, brake performance, tyre properties or setup is transferred.

This is a visual experiment. The brake is represented as supplied by the stock wheel model, with the wheel transform. Separate stationary caliper motion, brake glow, extreme steering clearance, arbitrary LODs and other models remain unverified.

Both GT4 stock donors passed on the GT2 NSX. For each donor the matched and unmodified runs agreed on 219 state hashes through tick 218 and 16 sampled wheel poses. The controls now include the GT4 volume, so compare within each pair. The matched scale was independently checked against the host width and radius ratios. The front and rear retained 299.8 and 313.7 mm tyre radii with 214.8 and 244.9 mm running widths. The grey fill disappeared, with the donor's dark disc visible in the opening. The caliper graphic currently turns with the brake assembly. Do not describe this as a fully articulated brake.