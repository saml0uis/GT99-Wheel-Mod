"""Stage only in an empty, disposable work directory. Upstream is read with git archive."""
from pathlib import Path
import subprocess
import sys
import zipfile
import tempfile

REV = "dae546d700e459fc0fb9b0e0d51baee0a1c46ec5"
HERE = Path(__file__).resolve().parent

def patch(path, pairs):
    text = path.read_text(encoding="utf8")
    for old, new in pairs:
        if text.count(old) != 1:
            raise RuntimeError(f"{path}: expected one match for {old!r}")
        text = text.replace(old, new)
    path.write_text(text, encoding="utf8", newline="\n")

def stage(src):
    # This function is for a newly extracted snapshot only.
    draw = src / "systems/draw/src/convert"
    (draw / "rim_lab.rs").write_bytes((HERE / "rim_lab.rs").read_bytes())
    patch(draw / "car.rs", [
        ("use engine_render::{AlphaMode,", '#[path="rim_lab.rs"] mod rim_lab;\nuse engine_render::{AlphaMode,'),
        ("    Ok(DrawableCar {", "    let mut built = DrawableCar {"),
        ("    })\n}\n\n/// GT4's program", """    };
    rim_lab::preview(r,id,opts,&mut built);
    Ok(built)
}

/// GT4's program""")
    ])
    anchor = "                    let r = wheel_rotation(p, wheel);"
    patch(src / "systems/game/src/race_draw.rs", [(anchor, anchor + """
                    if hub && !mirror && std::env::var_os("RIM_TRACE").is_some() {
                        eprintln!("FIT {wheel} garage={:?} race={:?} scale={s:.5?} centre={:.5?} steer={:.6} spin={:.6} basis={r:.5?}",
                            self.garage[a], race[a],p.place,p.steer,p.spin);
                    }""")])
    # Diagnostic cameras only. Leave the unmodified headless CRT on unless requested.
    anchor = '    let look = CarLook::named(&std::env::var("GTL_CARLOOK_CAM").ok()?)?;'
    patch(src / "systems/game/src/race_draw.rs", [(anchor, """
    let name = std::env::var("GTL_CARLOOK_CAM").ok()?;
    let look = match name.as_str() {
        "rim-left" | "rim-right" => {
            let sign = if name == "rim-left" { -1.0 } else { 1.0 };
            CarLook {eye: [sign*2.45, 0.42, -2.05], look: [sign*0.8, 0.22, -1.25], fov_deg: 34.}
        },
        _ => CarLook::named(&name)?,
    };""")])
    anchor = '        r.set_screen_crt(Some(crate::tube::SCREEN_LINES));'
    patch(src / "systems/game/src/script.rs", [(anchor,anchor+"""
        if std::env::var_os("RIM_CLEAR").is_some() {r.set_crt(false);}""")])
    anchor = '        let posed = self.car.base.posed(|i| {'
    patch(src / "systems/game/src/race_draw.rs", [(anchor, """
        let filter=std::env::var("RIM_LAYER").unwrap_or_default();
        let posed = self.car.base.posed(|i| {
            if !filter.is_empty(){
                let name=self.car.parts.iter().find(|p|p.item==Some(i)).map(|p|p.name.as_str()).unwrap_or("");
                let corner=match self.roles.get(i).copied().flatten()? {
                    Role::Own{wheel,..}|Role::Wheel{wheel,..}=>Some(wheel),_=>None
                };
                let rim=matches!(name,"hub"|"rim");
                let keep=match filter.as_str(){
                    "rim"=>corner==Some(1)&&rim,
                    "tire"=>corner==Some(1)&&!rim&&!name.contains("brake"),
                    "brake"=>corner==Some(1)&&name.contains("brake"),
                    "body"=>corner.is_none(),
                    "no-body"=>corner==Some(1),
                    "no-brake"=>!name.contains("brake"),
                    "no-rim"=>!rim,
                    "no-tire"=>corner.is_none()||rim||name.contains("brake"),
                    _=>true
                };
                if !keep{return None;}
            }""")])
    patch(src / "systems/game/src/race_draw.rs", [
        ('p.name.contains("tread") || p.name == "hub"', 'p.name.contains("tread") || matches!(p.name.as_str(),"hub"|"paired hub")'),
        ('hub: p.name == "hub",', 'hub: matches!(p.name.as_str(),"hub"|"paired hub"),'),
        ('matches!(name,"hub"|"rim")','matches!(name,"hub"|"paired hub"|"rim")'),
        ('let s = race[a].scale_from(&self.garage[a], hub);','''// Apply the recipient tyre envelope to all three layers together.
                    let paired = hub && self.car.parts.iter().any(|p| p.item==Some(i) && p.name=="paired hub");
                    let s = race[a].scale_from(&self.garage[a], hub && !paired);'''),

    ])
    manifest = src / "apps/game/Cargo.toml"
    patch(manifest,[('name = "game"', 'name = "wheel-proof"'),
                    ('[dependencies]', '''[[bin]]
name = "wheel-probe"
path = "src/probe.rs"

[dependencies]
ovol.workspace = true
title-gt3 = { path = "../../content/titles/gt3" }
title-gt4 = { path = "../../content/titles/gt4" }''')])
    (src / "apps/game/src/probe.rs").write_bytes((HERE / "probe.rs").read_bytes())

if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("prepare.py PATH_TO_OPENGTLEGACY NEW_SCRATCH_DIR")
    upstream, dest = (Path(a).resolve() for a in sys.argv[1:])
    if dest.is_relative_to(upstream) or dest.is_relative_to(HERE):
        sys.exit("Stage outside both repositories")
    dest.mkdir(exist_ok=False)
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        archive = Path(tmp) / "src.zip"
        subprocess.run(["git", "-C", upstream, "archive", "--format=zip", "-o", archive, REV], check=True)
        with zipfile.ZipFile(archive) as z:
            z.extractall(dest)
    stage(dest)
