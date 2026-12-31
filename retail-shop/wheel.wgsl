// Private wheel packet. Inactive carriers collapse to a point.
    if v.uv.y == -73.0 && all(textureDimensions(tex,0)==vec2<u32>(64u,81u)) {
        let j = i32(v.uv.x)*2;
        let ix = vec2<i32>(j%64,48+j/64);
        let shape = textureLoad(tex,ix,0);
        let at = textureLoad(tex,ix+vec2<i32>(1,0),0);
        let kind = i32(round(shape.w*255.0));
        let radius = v.position.y * 0.98;
        let off = vec3<f32>(v.position.x - 0.001 - shape.x*radius,(shape.yz*2.0-1.0)*radius);
        var pos = item.model * vec4<f32>(off,1.0);
        if kind==2 {
            // Upright. Remove rotation about the rolling axis, respecting mirrored
            // winding and the measured radius and plane scales of the GT2 transform.
            let axis = item.model[0].xyz;
            let dir = normalize(axis);
            let up = vec3<f32>(0.0,1.0,0.0);
            let side = normalize(cross(dir,up));
            let sy = length(item.model[1].xyz);
            let sz = length(item.model[2].xyz);
            let hand = sign(dot(cross(dir,item.model[1].xyz),item.model[2].xyz));
            let t = item.model[3].xyz + axis*off.x;
            pos = vec4<f32>(t+cross(side,dir)*sy*off.y+side*hand*sz*off.z,1.0);
        }
        if kind==0 {pos=item.model[3];}
        o.world=pos.xyz;
        o.clip=frame.view_proj*pos;
        o.normal=vec3<f32>(0.0);
        o.uv=at.xy*vec2<f32>(1.0,64.0/81.0);
    }
