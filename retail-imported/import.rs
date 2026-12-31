fn imported(hc:&mut Car,ht:&mut TexSet){
    let ws=&mut hc.visual.wheels;
    assert_eq!(ws.len(),4);
    let set=&mut hc.visual.body;
    for w in ws {
        assert!(w.place<4 && !w.parts.is_empty());
        let first=hc.id.starts_with("gt1-");
        let pi=*w.parts.iter().find(|&&i|set.parts[i as usize].name==if first{"tyre"}else{"rim"}).unwrap() as usize;
        let outer=w.radius_m.unwrap();
        assert!(outer.is_finite() && outer>0.1 && outer<0.9);
        if !first{
            assert!(w.parts.iter().any(|&i|set.parts[i as usize].name=="tire"));
            for &bi in &w.parts{
                let bp=&mut set.parts[bi as usize];
                if bp.name=="brake"||bp.name=="brake_glow"{
                    let mut bm=set.meshes[bp.mesh as usize].clone();
                    bm.positions=Positions::F32(vec![[0.,0.,0.];points(&bm).len()]);
                    if let Some(d)=hc.draw.as_mut(){d.body.meshes.push(d.body.meshes[bp.mesh as usize].clone());}
                    bp.mesh=set.meshes.len() as u32;
                    set.meshes.push(bm);
                }
            }
        }
        let mut p=set.parts[pi].clone();
        let mut m=set.meshes[p.mesh as usize].clone();
        let pts=points(&m);
        let plane=pts.iter().map(|v|v[0]).fold(0.,f32::max);
        let radius=pts.iter().map(|v|v[1].hypot(v[2])).fold(0.,f32::max);
        let radius=if first {outer*0.73}else{radius};
        if first{
            // GT1 has one 16-section wheel. Preserve its tread and inner
            // face. Rebuild the outside fan as a sidewall ring.
            assert!(pts.len()==65 && m.ranges.len()==1);
            let mut band=m.clone();
            let mut pos=pts.clone();
            let uv=band.uvs.as_mut().unwrap();
            let mut tri=match &band.indices{Indices::U16(x)=>x.iter().map(|&i|i as u32).collect::<Vec<_>>(),Indices::U32(x)=>x.clone()};
            assert_eq!(tri.len(),186);
            assert!((0..16u32).all(|k| tri[3*k as usize..3*k as usize+3]==[0,k+1,1+(k+1)%16]));
            tri.drain(..48);
            for i in 0..16u32{
                let p=pts[i as usize+1];
                let n=p[1].hypot(p[2]);
                pos.push([p[0],p[1]*radius/n,p[2]*radius/n]);
                let u=uv[i as usize+1];
                let v=uv[0];
                uv.push([v[0]+(u[0]-v[0])*0.94,v[1]+(u[1]-v[1])*0.94]);
                let j=(i+1)%16;
                tri.extend([1+i,1+j,65+j,1+i,65+j,65+i]);
            }
            band.ranges[0].count=tri.len() as u32;
            band.positions=Positions::F32(pos);
            band.indices=Indices::U32(tri);
            assert!(band.colors.is_none() && band.normals.is_none() && band.extra.is_empty());
            let mut shell=p.clone();shell.mesh=set.meshes.len() as u32;set.meshes.push(band);
            w.parts.push(set.parts.len() as u32);set.parts.push(shell);
        }
        assert!(plane>0.02 && plane<0.4 && radius>outer*0.35 && radius<outer);
        p.name="hub".into();
        let mut tex=ht.textures[0].clone();
        tex.width=64;
        tex.height=81;
        tex.mips=false;
        tex.name=format!("carrier-{}",w.place);
        let mut pixels=vec![0u8;64*81*4];
        pixels[20480..20484].copy_from_slice(b"GW7\0");
        pixels[20484]=w.place;
        tex.pixels=Pixels::Rgba8(pixels);
        let mut mat=set.materials[m.ranges[0].material as usize].clone();
        mat.texture=Some(TexRef{texture:ht.textures.len()as u32,palette:0});
        ht.textures.push(tex);
        mat.name="Wheel".into();
        mat.variants.clear();mat.light=None;mat.alt=None;mat.reflection=None;
        mat.sampler=Sampler::Nearest;
        mat.wrap=[Wrap::Clamp;2];
        mat.alpha=Alpha::Clip{cutoff:0.16};mat.double_sided=true;
        const N:u16=1023;
        m.positions=Positions::F32(vec![[plane,radius,0.];N as usize]);
        m.normals=None;m.colors=None;m.extra.clear();
        m.uvs=Some((0..N).map(|i|[i as f32,-73.]).collect());
        m.indices=Indices::U16((0..N).collect());
        m.ranges.truncate(1);
        let r=&mut m.ranges[0];
        r.first=0;r.count=N as u32;r.band=0;r.material=set.materials.len()as u32;
        if let Some(d)=hc.draw.as_mut(){
            let f=&mut d.body;
            let mut matfact=f.materials[set.meshes[p.mesh as usize].ranges[0].material as usize].clone();
            matfact.texels=Some(ovol::models::records::draw::TexelAlpha{min:0,max:255,clear:1,partial:1});
            f.materials.push(matfact.clone());f.materials.push(matfact);
            let mut mf=f.meshes[p.mesh as usize].clone();
            mf.ranges.truncate(1);
            mf.ranges[0].runs.truncate(1);
            let run=&mut mf.ranges[0].runs[0];
            run.triangles=N as u32/3;
            use ovol::models::records::draw::{NativeState,TexelPart};
            let NativeState::Gs(mut alpha)=d.states[run.state as usize] else {panic!("not GT4")};
            alpha.test.ate=true;alpha.test.atst=5;alpha.test.aref=20;alpha.test.afail=Some(0);
            alpha.fbmsk=0;
            alpha.prim=alpha.prim.map(|p|p&!64);
            run.texels=TexelPart::Passing;
            run.state=d.states.len() as u32;
            d.states.push(NativeState::Gs(alpha));
            f.meshes.push(mf.clone());
            mf.ranges[0].runs[0].triangles=32;
            f.meshes.push(mf);
            f.parts.push(f.parts[pi].clone());
        }
        set.materials.push(mat);
        p.mesh=set.meshes.len() as u32;
        set.meshes.push(m);
        set.parts[pi]=p.clone();
        // Native textured faces are a separate circular surface. The same
        // 3D selection token is transparent across the visible area.
        let mut face=set.meshes[p.mesh as usize].clone();
        let mut fm=set.materials[face.ranges[0].material as usize].clone();
        let tx=layer(ht.textures[0].clone(),[0;4],0);
        fm.texture=Some(TexRef{texture:ht.textures.len()as u32,palette:0});
        ht.textures.push(tx);
        face.ranges[0].material=set.materials.len() as u32;set.materials.push(fm);
        let mut a=vec![[plane,radius*0.,0.]];
        let mut uv=vec![[0.5,24./49.]];let mut tri=Vec::<u16>::new();
        for k in 0..32u16 {
            let (sy,sz)=(k as f32*std::f32::consts::TAU/32.).sin_cos();
            a.push([plane,sy*radius,sz*radius]);
            uv.push([0.5+0.48*sz,(24.-23.*sy)/49.]);
            tri.extend([0,k+1,1+(k+1)%32]);
        }
        face.positions=Positions::F32(a);
        face.uvs=Some(uv);
        face.ranges[0].count=tri.len() as u32;
        face.indices=Indices::U16(tri);
        p.mesh=set.meshes.len() as u32;set.meshes.push(face);
        w.parts.push(set.parts.len()as u32);set.parts.push(p);
    }
}
