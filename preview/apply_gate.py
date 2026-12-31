"""Apply after prepare.stage, exclusively to an isolated snapshot."""
from pathlib import Path
HERE=Path(__file__).resolve().parent
def stage(src):
 def edit(name,*changes):
    p=src/name
    text=p.read_text(encoding='utf8')
    for old,new in changes:
        if text.count(old)!=1: raise ValueError((name,old,text.count(old)))
        text=text.replace(old,new)
    p.write_text(text,encoding="utf8")
 def put(name,filename):
    (src/name).write_bytes((HERE/filename).read_bytes())
 draw='systems/draw/'
 game='systems/game/src/'
 menu='systems/menu/src/'
 edit(draw+'Cargo.toml',('[dependencies]','''[dependencies]
serde_json.workspace=true
title-gt3={path="../../content/titles/gt3"}
title-gt4={path="../../content/titles/gt4"}'''))
 edit(draw+'src/lib.rs',('pub use convert::car::load_car;','pub use convert::car::{load_car,rims};'))
 edit(draw+'src/convert/car.rs',('use ovol::io::Ovol;', '#[path="rims.rs"] pub mod rims;\nuse ovol::io::Ovol;'))
 put(draw+'src/convert/rims.rs','rims.rs')
 put(menu+'gtauto/wheels.rs','wheels.rs')
 edit(menu+'gtauto/mod.rs',('pub struct GtAuto {','pub struct GtAuto {\n    browser: wheels::Browser,'),('            open: false,','            browser: Default::default(),\n            open: false,'),
 ('let own = self.model.wheels.first().filter(|w| w.state == State::Owned);\n            return own.map_or(Outcome::Stay, |w| Outcome::Wheel(w.id));','self.open_wheels(); return Outcome::Stay;'))
 edit(game+'garage/gtauto.rs',('let can = wheels::offered(v.c);','let can = if v.c.id.starts_with("gt3-") || v.c.id.starts_with("gt4-") {Some(Ok(()))}else{wheels::offered(v.c)};'))
 edit(game+'options.rs',('text: self.saves.edit.is_some(),','text: self.saves.edit.is_some() || self.menu.gtauto.typing_wheels(),'))
 edit(game+'saves.rs',('pub(crate) fn typed(&mut self, c: char) {','pub(crate) fn typed(&mut self, c: char) {\n        if self.menu.gtauto.typing_wheels(){self.menu.gtauto.type_wheel(c);return;}'))
 edit('apps/game/src/main.rs',('fn main() -> ExitCode {','fn main() -> ExitCode {\n    draw::rims::warm();'))
 edit(menu+'turntable.rs',('let hub = wheel.and_then(|w| {','let token = wheel.filter(|&x|x>=draw::rims::FIRST);\n        let hub = wheel.filter(|_|token.is_none()).and_then(|w| {'),
 ('let mut c = draw::load_car(r, o, id, &opts).map_err(|e| e.to_string())?;', '''let mut c = match token.and_then(|n|draw::rims::show(r,o,id,variant,n).ok()){
            Some(c)=>c,
            None=>draw::load_car(r,o,id,&opts).map_err(|e|e.to_string())?,
        };'''))
 put(draw+'src/convert/brake.rs','brake.rs')
 edit(draw+'src/convert/rim_lab.rs',
 ('use super::*;', '#[path="brake.rs"] mod brake;\nuse super::*;'),
 ('    let mut changes = Vec::new();','    let mut changes = Vec::new();\n    let mut stationary = Vec::new();'),
 ('''            let mut cv = Conv::new(r, look_of(Some(Title::Gt4)), Some(tex), true, true);
            cv.facts = Some((&facts.states, &facts.body));
            let mut temp = Drawable::default();''','''            if role==PartRole::Brake {
                let fixed=brake::split(&mut mesh)?;
                let mut extra=Drawable::default();
                let mut still=Conv::new(r,look_of(Some(Title::Gt4)),Some(tex),true,true);
                still.facts=Some((&facts.states,&facts.body));
                let slot=still.place(&set.materials,(SPACE_BODY,inst.mesh),&fixed,inst,inst.variant,None,&mut extra)
                    .map_err(|e|e.to_string())?.ok_or("missing caliper")?;
                for &k in &indices {
                    let mut part=car.parts.iter().find(|p|p.item==Some(k)).ok_or("no brake slot")?.clone();
                    part.name="caliper tread outside".into();part.bounds=None;
                    let mut item=extra.items[slot];item.transform=car.base.items[k].transform;
                    stationary.push((part,item));
                }
            }
            let mut cv = Conv::new(r, look_of(Some(Title::Gt4)), Some(tex), true, true);
            cv.facts = Some((&facts.states, &facts.body));
            let mut temp = Drawable::default();'''),
 ('    for (slots, role, item, passes) in changes {','''    for (mut p,item) in stationary {
        p.item=Some(car.base.items.len());
        car.base.items.push(item);car.parts.push(p);
    }
    for (slots, role, item, passes) in changes {'''))
 edit(game+'race_draw.rs',('                    let r = wheel_rotation(p, wheel);','''                    let fixed = !hub && self.car.parts.iter().any(|part|part.item==Some(i)&&part.name=="caliper tread outside");
                    let pose=if fixed { physics::WheelPose{spin:0.,..*p} }else{*p};
                    let r = wheel_rotation(&pose, wheel);
                    if fixed && !mirror && std::env::var_os("RIM_TRACE").is_some(){
                        eprintln!("CALIPER {wheel} centre={:.5?} steer={:.6} camber={:.6} stroke={:.6} rotor={:.6} fixed={:.6} basis={r:.5?}",
                            p.place,pose.steer,pose.camber,pose.stroke,p.spin,pose.spin);
                    }'''))

 edit(game+'lib.rs',('    pub fn tick(&mut self, input: TickInput, observers: &mut [&mut dyn Observer<GameEvent>]) {','    pub fn tick(&mut self, input: TickInput, observers: &mut [&mut dyn Observer<GameEvent>]) {\n        self.menu.gtauto.poll_wheels();'))
 edit(menu+'gtauto/draw.rs',('let hubs = match (ovol, self.wheels()) {','let hubs = match (draw::rims::picture_volume(), self.wheels()) {'))
