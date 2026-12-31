# Private.4 retail review

The [preview guide](Preview.md) covers installation and controls. These checks used the disposable GT99 0.9.3 installation in D:/Gt99/Wheel-Lab/Rims/Mixed. Paths below are relative to D:/Gt99/Wheel-Lab/Rims/Order. Screenshots, local careers, game files and diagnostic tools stay outside the package.

**GT99-Mod-Manager-Rims-0.2.0-private.4-win64.zip** is 5,205,779 bytes. SHA-256 is `2b8014e9da9842e68e3a5b9d0b18352cad3512d074f31f55a3f1ed3c17465f80`. The extracted archive had 39 files and passed its file manifest checks.

## Manager and restore

- The standalone manager now reconstructs the requested combination from the verified original, validates the mounted files and prior executable, and stages the required changes with recovery records. Rims and Events have independent controls. A recognized private.3 installation can stay enabled. Earlier prototypes need their matching removal tools. A foreign reader configuration blocked a change without replacing the game.
- A hidden Windows Forms harness exercised manager drag/drop, review, cancel and approval. With private.3 Rims already on, Valley Run enabled in 22.8 s after approval. The final renderer upgrade and Rome Night Run repeated this path in about 26 s for migration and 28.5 s for activation. See proof/orderStart-active.png and proof/orderRome-active.png.
- Pausing Events took 22.9 s and resuming took 20.1 s. Design files, renderer, generated shop, content indexes, event files, ID history and test careers kept their hashes and write times across that cycle. Rims off and on with Events active took 11.1 and 18.7 s respectively. The reviewed installation reused 14,197,873 bytes of designs. Generated shop and renderer files used another 246,566 and 1,777,048 bytes respectively. A fresh catalogue scan can still take minutes.
- The manager extracted from the ZIP restored both together in 16.3 s after confirmation. The original executable matched SHA-256 `21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599`. Only the expected generated renderer and shop files disappeared from the tracked set. All 12 sampled career files and eight tracked event files retained hashes and timestamps. See preRestore.txt and postRestore.txt.

## Rendering and owned cars

Retail headless tests used logical menu input and the installed game. Side views use a diagnostic camera copy with the same renderer. Neither diagnostic camera is shipped.

- The stock GT2 face overlay skipped other titles. The adapter fills the added face material on GT1/3/4 while leaving the GT2 path intact. The GT1 Roadster ’89 reproduced black faces under private.3. With only 1,360 Cr both the Chevrolet Camaro Z28 and BB 001 previewed correctly. Separate funded purchases displayed distinct faces after restart. See old041/camaro.png, low/camaro.png, low/bb.png, road1Run/run.png, road2Run/run.png and carlFaces/{camaro,bb}.png.
- The old GT1 tyre opening measured 204.24 mm radius against about 200.15 mm of lip. A GT4 Acura design on the Roadster now uses its installed GT4 visual tyre. At all four corners the opening was 181.52 mm inside a 216.10 mm lip, preserving the original visual radius of 279.785 mm and width of 204.834 mm. See tryGt4/original.png and road4Run/run.png. Independent rims use a shared tyre from their title when needed. GT2–4 recipients retain their original tyre visuals. These are render changes only.
- The GT4 Lotus Carlton had actually saved GT3 Code RAW RAW001_S as 0x808d006e while its tile said Original. Display adapters now read the fitted state. A populated four-car test garage exercised switching and GT Auto purchases. The Carlton retained 8,000 of 10,000 Cr after backing out, returning and restarting. The tile can show the legacy code YO141. See carl/reopened.png, carlRe/cat.png and carlSide/run.png. The GT4 CLK 55 AMG and GT3 RUF CTR2 also showed GT4 rims after restart in clkRun/run.png and rufRun/run.png. The complete failure to change those cars was not reproduced with these designs.

## GT2 race cars at night

The stock converter can choose separate night wheel batches. Fitting only day batches left empty wheels despite the correct save. The runtime now fits the night set when present and preserves the existing day-wheel fallback. No career field or simulation changes were required.

- Denso Sard Supra GT ’99 bought the GT4 BP Falken RX-7 rims in private.3. Compare supraOld/run.png with supraNew/run.png at Rome Night using the same save after migration. See supraReal/run.png for the regular game camera and supraRome/road.png for the custom Rome Night Run career race.
- The TVR Speed 12 received the weight reduction prerequisite through the retail debug controls and the racing modification through the retail purchase path. The RM model gt2-vs12r retained 0x80ab0176, including its variant bit. See tvrRM/paid.png, tvrRMnight/run.png and nightFixed/run.png. The 16-car daytime career race is in finalRace/road.png and careerDay/road.png. The Rome Night career race is in romeRace/road.png. Both cars show the fitted rims in motion. Matched free-drive player body records were unchanged.

This is targeted coverage. Physical gamepads, power interruption, every donor, camera distance, AI combination and the original user's debug career remain unverified.