"""Specialize the shared wheel-only source readers for the compiler and renderer."""
from pathlib import Path
import sys,shutil
reference,gen,dst=map(Path,sys.argv[1:])
dst.mkdir(parents=True,exist_ok=True)
for name in ('stage.rs','facts.rs','numbers.txt'):
 shutil.copyfile(gen/name,dst/name)
for name in ('car','view','mod','scene','walk','gs','mdls','bc','cull','wheels'):
 (dst/'draw').mkdir(exist_ok=True)
 shutil.copyfile(reference/f'content/titles/gt4/src/draw/{name}.rs',dst/f'draw/{name}.rs')
def change(file,edits):
 s=file.read_text(encoding='utf8')
 for before,after in edits:
  assert s.count(before)==(2 if before=="use title_gt4::draw::{" else 1),before
  s=s.replace(before,after)
 (dst/file.name if file.parent==gen else file).write_bytes(s.encode())
change(gen/'compiler.rs',[('use title_gt4::draw::{','use crate::draw::{'),('mod facts;','mod facts;\nmod draw;\npub use title_gt4::{data,vol};')])
car=dst/'draw/car.rs'
s=car.read_text()
s=s[:s.index('pub fn from_disc(')]+s[s.index('pub fn car('):]
car.write_bytes(s.encode())
change(car,[('let lit = view::build(&input, "night")?;','let lit = view::View::default();')])
change(dst/'draw/view.rs',[('for lod in 0..3u8 {','for lod in 0..0u8 {'),('if body.m.models > 2 {','if false && body.m.models > 2 {')])

# GT3 only needs the wheel subtree as well. Leave the shared game crates alone.
third=dst/'third'
third.mkdir(exist_ok=True)
for name in ('view','car','scene','tags','files','gs','mod'):
 shutil.copyfile(reference/f'content/titles/gt3/src/draw/{name}.rs',third/f'{name}.rs')
v=third/'view.rs'
s=v.read_text()
s=s[:s.index('    let sets = if m.material_sets.is_empty()',s.index('pub fn build(cf:'))]+s[s.index('    if let Some((fr, rr)) = axles {',s.index('pub fn build(cf:')):]
v.write_bytes(s.replace('use crate::course::model::repeats;', 'use title_gt3::course::model::repeats;').encode())
p=dst/'compiler.rs'
s=p.read_text().replace('mod draw;', 'mod draw;\nmod third;').replace('use title_gt3::draw::{','use crate::third::{')
p.write_bytes(s.encode())


# Only the independent wheel and tyre subtrees of the selected source
# are needed. Reuse these conversions when resolving a design at runtime.
source=(gen/'render.rs').read_text()
source=source.replace('use title_gt4::draw::{','use crate::draw::{').replace('use title_gt3::draw::{','use crate::third::{')
source+='\nmod draw;\nmod third;\npub use title_gt4::{data,vol};\n'
(dst/'render.rs').write_bytes(source.encode())

# GT3 showroom wheels can have a single draw tree with no LOD selector.
# Preserve the tagged race path when present.
change(v,[('let wdraws = all_draws(wm);','let wdraws = all_draws(wm); let top=wdraws.iter().filter_map(|d|d.lod).min();'),
          ('d.lod == Some(0)', 'd.lod == top')])
