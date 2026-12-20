// SPDX-License-Identifier: AGPL-3.0-or-later
struct Camera {
    // sun.w aktiviert die Kontaktflächen unabhängig von der Schattenkarte.
    vp:mat4x4f, inv:mat4x4f, light:mat4x4f, eye:vec4f, sun:vec4f,
    stop:vec4f, zone:vec4f, prev:mat4x4f, screen:vec4f, options:vec4f,
    daylight:vec4f, ground:vec4f, sky:vec4f, asphalt:vec4f, granite:vec4f,
    paving:vec4f, approaching:vec4f, boarding:vec4f, reflections:vec4f, sway:vec4f
}
@group(0) @binding(0) var<uniform> cam:Camera;
@group(0) @binding(1) var atlas:texture_2d_array<f32>;
@group(0) @binding(2) var tiles:sampler;
@group(0) @binding(3) var depth:texture_depth_2d;
@group(0) @binding(4) var shadows:sampler_comparison;

@group(0) @binding(5) var water:texture_2d<f32>;
@group(0) @binding(6) var filtering:sampler;

struct Pixel {
    @builtin(position) clip:vec4f,
    @location(0) pos:vec3f,
    @location(1) normal:vec3f,
    @location(2) @interpolate(flat) color:u32,
    @location(3) uv:vec2f,
    @location(4) previous:vec4f
}
fn wind(p:vec3f,color:u32)->vec3f {
    if color>>24u!=8u || cam.sway.x==0. {return p;}
    let phase=cam.sway.w*cam.sway.y+(p.x+p.z)*cam.sway.z;
    let amount=cam.sway.x*smoothstep(1.,6.,p.y);
    return p+vec3f(sin(phase),0.,.5*cos(phase*1.3))*amount;
}
@vertex fn shadow_depth(@location(0) original:vec3f,@location(1) n:vec3f,@location(2) color:u32,@location(3) uv:vec2f)->Pixel {
    let p=wind(original,color);
    return Pixel(cam.light*vec4f(p,1.),p,n,color,uv,vec4f(0.));
}
@fragment fn cutout(i:Pixel) {
    if i.color>>24u==8u && leaf_mask(i.uv,i.pos)<0. {discard;}
}
@vertex fn vertex(@location(0) original:vec3f,@location(1) normal:vec3f,@location(2) color:u32,@location(3) uv:vec2f)->Pixel {
    let p=wind(original,color);
    var o:Pixel;
    o.clip=cam.vp*vec4f(p-cam.eye.xyz,1.);
    o.pos=p; o.normal=normal; o.color=color; o.uv=uv;
    o.previous=cam.prev*vec4f(p-cam.eye.xyz,1.);
    return o;
}
@vertex fn moving(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) color:u32,@location(3) uv:vec2f,@location(4) old:vec3f)->Pixel {
    return Pixel(cam.vp*vec4f(p-cam.eye.xyz,1.),p,n,color,uv,cam.prev*vec4f(old-cam.eye.xyz,1.));
}
@vertex fn mirror(@location(0) original:vec3f,@location(1) n:vec3f,@location(2) color:u32,@location(3) uv:vec2f)->Pixel {
    let p=wind(original,color);
    return Pixel(cam.vp*vec4f(vec3f(p.x,-p.y,p.z)-cam.eye.xyz,1.),p,n,color,uv,vec4f(0.));
}
fn hash(p:vec2f)->f32{
    var t=fract(vec3f(p.xyx)*vec3f(.1031,.1030,.0973));
    t+=dot(t,t.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}
fn noise(p:vec2f)->f32{
    let b=floor(p);
    let u=smoothstep(vec2f(0.),vec2f(1.),fract(p));
    return mix(mix(hash(b),hash(b+vec2f(1.,0.)),u.x),mix(hash(b+vec2f(0.,1.)),hash(b+1.),u.x),u.y);
}
// Explizite Stufen beziehen sich auf das 1024er Original mit elf Stufen.
// Beim verkleinerten Atlas dieselbe Filterbreite in der Welt beibehalten.
fn atlas_level(level:f32)->f32 {
    return max(0.,level + f32(textureNumLevels(atlas)) - 11.);
}

fn leaf_mask(uv:vec2f,p:vec3f)->f32{
    return textureSampleLevel(atlas,tiles,uv,7,atlas_level(1.)).a-.49;
}
fn sky_color(dir:vec3f)->vec3f{
    let h=clamp(dir.y,0.,1.);
    let s=max(dot(dir,cam.sun.xyz),0.);
    let rays=dir.xz/max(h+.085,.02)*vec2f(2.42,3.8);
    let density=noise(rays)*.56+noise(rays*2.35)*.27+noise(rays*6.2)*.12+noise(rays*12.)*.05;
    let cloud=smoothstep(.52,.77,density);
    let blue=mix(vec3f(1.43,1.31,1.14),vec3f(.077,.29,.61),pow(h,.32));
    let white=mix(vec3f(.56,.64,.78),vec3f(1.88,1.76,1.54),density);
    let sun=vec3f(1.,.72,.38)*(pow(s,9.)*.8+pow(s,85.)*2.+pow(s,2200.)*9.+smoothstep(.99989,.99998,s)*42.);
    return mix(blue,white,cloud)+sun*(1.-cloud*.7);
}
struct Sky { @builtin(position) pos:vec4f, @location(0) ray:vec3f }
fn sky_triangle(n:u32,z:f32)->Sky{
    let p=vec4f(f32(n&1u)*4.-1., f32(n>>1u)*4.-1.,z,1.);
    let r=cam.inv*p;
    return Sky(p,r.xyz);
}
@vertex fn sky_vertex(@builtin(vertex_index) n:u32)->Sky{
    return sky_triangle(n,1.);
}
@vertex fn sky_vertex_tablet(@builtin(vertex_index) n:u32)->Sky{
    return sky_triangle(n,0.);
}
@fragment fn sky(s:Sky)->@location(0) vec4f{
    return vec4f(sky_color(normalize(s.ray)),cam.options.w);
}

fn light_level(p:vec3f,n:vec3f)->f32{
    if cam.options.z==0. {return 1.;}
    let proj=cam.light*vec4f(p+n*.058,1.);
    let q=proj.xy*vec2f(.5,-.5)+.5;
    let extent=max(abs(proj.x),abs(proj.y));
    let z=proj.z-.0004;
    if extent>=1. {return .48;}
    var visibility=textureSampleCompareLevel(depth,shadows,q,z);
    if cam.options.y<.5 {
        let v=cam.options.z*1.14;
        for(var j=0;j<4;j++) {
            let r=vec2f(select(-1.,1.,(j&1)==0),select(-1.,1.,(j&2)==0));
            let offset=vec2f(r.x*.91+r.y*.42,r.y*.91-r.x*.42);
            visibility+=textureSampleCompareLevel(depth,shadows,q+v*offset,z);
        }
        visibility*=.2;
    }
    return mix(visibility,.48,smoothstep(.78,1.,extent));
}
// Alle Fensterprofile einschließlich ihrer Silhouetten liegen im Materialpaket.
fn facade_layer(base:vec3f,mat:u32)->i32 {
    let choice=i32(hash(base.xy+base.z)*3.);
    return select(3+min(choice,2),6,mat==13u);
}
fn facade(uv:vec2f,base:vec3f,mat:u32,dx:vec2f,dy:vec2f)->vec4f {
    let layer=facade_layer(base,mat);
    let flip=vec2f(1.,-1.);
    let bay=textureSampleGrad(atlas,tiles,uv*flip,layer,dx*flip,dy*flip);
    let wall=textureSampleGrad(atlas,tiles,uv*.88,2,dx*.88,dy*.88);
    let stone=base*(vec3f(.22)+wall.rgb*vec3f(1.05,1.10,1.19));
    let gray=dot(bay.rgb,vec3f(.28,.61,.11));
    let frame=mix(bay.rgb,gray*base,.44)*vec3f(.99,1.,1.02);
    let glazing=bay.a*(1.-smoothstep(.42,.71,bay.g));
    return vec4f(mix(stone,frame,bay.a),glazing);
}

// Die Haltezone wird nur in die Fahrbahn eingefärbt. Schatten und Körnung
// bleiben im Asphalt sichtbar, die Begrenzung bleibt auch im Schatten hell.
fn stop_area(road:vec3f, position:vec2f, distance_to_eye:f32)->vec3f {
    let f=cam.stop.zw;
    let d=position-cam.stop.xy;
    let q=abs(vec2f(dot(d,vec2f(-f.y,f.x)),dot(d,f)));
    let remaining=cam.zone.xy-q;
    let edge=min(remaining.x,remaining.y);
    if edge<0. || cam.zone.x==0. {return road;}
    let paint=mix(cam.approaching.rgb,cam.boarding.rgb,cam.zone.z);
    let feather=clamp(distance_to_eye*.001,.015,.1);
    let band=1.-smoothstep(.15-feather,.15+feather,edge);
    let stripe=remaining.y<.85 && fract((q.x-q.y)*1.5)<.48;
    let tick=remaining.x<.42 && fract(q.y*.5)<.1;
    var coverage=select(.19,.78,stripe || tick);
    // In Fahrtrichtung strecken, damit das H aus flachem Blickwinkel lesbar bleibt.
    let mark=q*vec2f(1.,.51);
    if max(mark.x,mark.y)<1.45 {
        let mip=clamp(log2(max(.01,distance_to_eye)*.68),0.,8.);
        coverage=max(coverage,textureSampleLevel(atlas,tiles,mark/2.9+.5,8,atlas_level(mip)).a);
    }
    return mix(road,paint,max(band,coverage));
}

fn glazing(r:vec3f, p:vec3f)->vec3f{
    let uv=vec2f(atan2(r.x,r.z)*13.4+p.x*.041, r.y*14.5+p.y*.055);
    let bay=abs(fract(uv)-.5);
    let line=smoothstep(.28,.31,bay.x)+smoothstep(.29,.32,bay.y);
    let reflection=mix(vec3f(.058,.093,.122),vec3f(.248,.231,.218),min(line,1.));
    let top=smoothstep(.23,.38,r.y-.095*hash(vec2f(floor(uv.x/5.),0.)));
    return mix(reflection,sky_color(r),top);
}

// Dieselbe Projektion für Farbbild, Normale und Rauheit. Die UV-Ableitungen
// bestimmen die Filterung auch unter flachen Blickwinkeln.
fn tile_uv(p:vec2f,mat:u32)->vec2f {
    if mat==2u {return p/4.7;}
    if mat==16u {return vec2f(p.x-.216*p.y,p.y+.216*p.x)/vec2f(3.55,1.95);}
    return p/vec2f(2.6,1.75);
}

fn surface(i:Pixel)->vec4f {
    // Ableitungen vor dem Verwerfen von Fragmenten für die anisotrope Filterung.
    let dx=dpdx(i.uv);
    let dy=dpdy(i.uv);
    let mat=i.color>>24u;
    let drivable=mat==2u || mat==16u;
    let pavement=mat==3u || mat==15u;
    let wall=mat==5u || mat==13u;
    let dpdxGrass=dpdx(i.pos.xz)*.29;
    let dpdyGrass=dpdy(i.pos.xz)*.29;
    let uv=tile_uv(i.pos.xz,mat);
    let du=tile_uv(dpdx(i.pos.xz),mat);
    let dv=tile_uv(dpdy(i.pos.xz),mat);
    if mat==14u && cam.sun.w==0. {discard;}
    let base=unpack4x8unorm(i.color).bgr;
    var c=base;
    if mat==17u {c=textureSampleGrad(atlas,tiles,i.uv,9,dx*2.35,dy*2.35).rgb;}
    let p=i.pos;
    let dir=normalize(p-cam.eye.xyz);
    let d=distance(cam.eye.xyz,p);
    if d>=cam.options.w {discard;}
    let normal=i.normal*inverseSqrt(max(dot(i.normal,i.normal),1e-8));
    let face=select(normal,-normal,dot(dir,normal)>0.);
    let sun=cam.sun.xyz;
    let vis=light_level(p,face);
    var n=face;
    var occlusion=1.;
    var roughness=1.;
    let detail=cam.reflections.w;
    let reach=select(62.,94.,detail>0.);
    if (drivable || pavement || wall) && d<reach {
        var m=vec4f(.5,.5,1.,1.);
        var u=vec3f(1.,0.,0.);
        var v=vec3f(0.,0.,-1.);
        var strength=cam.sky.w;
        if wall {
            m=textureSampleGrad(atlas,tiles,i.uv*.88,13,dx*.88,dy*.88);
            u=cross(vec3f(0.,1.,0.),normal);
            v=vec3f(0.,-1.,0.);
            strength=cam.paving.w;
        } else {
            m=textureSampleGrad(atlas,tiles,uv,select(12,11,mat==2u),du,dv);
            if mat==2u {strength=cam.ground.w;}
            if mat==16u {
                u=normalize(vec3f(1.,0.,-.216));
                v=normalize(vec3f(-.216,0.,-1.));
            }
        }
        let weight=strength*(1.-smoothstep(24.,reach,d));
        // Eine zweite Frequenz aus derselben Materialkarte bricht Wiederholungen im Nahbereich.
        if detail>0. && d<22. {
            let tile=select(uv,i.uv*.88,wall);
            let micro=textureSampleGrad(atlas,tiles,tile*3.7,select(select(12,11,mat==2u),13,wall),
                select(du,dx*.88,wall)*3.7,select(dv,dy*.88,wall)*3.7);
            let blend=.26*(1.-smoothstep(6.,22.,d));
            m=vec4f(m.xy+(micro.xy-vec2f(128./255.))*blend,m.z*mix(1.,micro.z,blend),m.w);
        }
        let slope=(m.xy*255.-128.)/127.;
        let offset=(u*slope.x+v*slope.y)*weight;
        n=normalize(face+offset-dot(offset,face)*face);
        occlusion=mix(1.,m.z,weight);
        roughness=mix(1.,m.w,weight);
    }
    let direct=max(0.,dot(n,sun))*vis;
    let facing=clamp(-dot(dir,n),0.,1.);
    let fresnel=pow(1.-facing,4.);
    let reflection=reflect(dir,n);
    let half_vector=normalize(sun-dir);
    let spec=max(dot(n,half_vector),0.);
    let grain=(hash(floor(i.clip.xy))-.5);
    let light_color=cam.daylight.rgb;
    let ambient=mix(cam.ground.rgb,cam.sky.rgb,n.y*.5+.5);
    let street=mix(vec3f(.71,.74,.79),vec3f(1.),smoothstep(0.,10.,p.y));
    // Warmes indirektes Licht auf sonnenabgewandten Flächen.
    let bounce=clamp(-dot(n,sun),0.,1.)*(1.-max(n.y,0.));
    var light=ambient*street*occlusion+light_color*(direct+.082*bounce);
    var emit=vec3f(0.);
    if drivable {
        let granite=mat==16u;
        let grain3=noise(p.xz*35.);
        let aggregate=noise(p.xz*6.7);
        let wetness=noise(p.xz*.78)*.42+noise(p.xz*.24)*.46+aggregate*.12;
        let film=smoothstep(cam.asphalt.w,cam.granite.w,wetness);
        let sample=textureSampleGrad(atlas,tiles,uv,select(0,1,granite),du,dv);
        c=sample.rgb*select(cam.asphalt.rgb,cam.granite.rgb,granite);
        if !granite {
            let other=textureSampleGrad(atlas,tiles,p.zx/vec2f(3.2,5.3),0,du.yx*4.7/vec2f(3.2,5.3),dv.yx*4.7/vec2f(3.2,5.3));
            c=mix(c,other.rgb*cam.asphalt.rgb,smoothstep(.19,.81,noise(p.xz*.19)));
        }
        c*=.93+.15*aggregate-.14*film;
        if cam.approaching.w>0. && d<72. {
            // Entlang der Fahrbahn statt relativ zum Bildschirm. In der Ferne
            // verschwinden feine Reparaturnähte vor den breiten Rollspuren.
            let wear=cam.approaching.w*(1.-smoothstep(34.,72.,d));
            let track=abs(abs(i.uv.y+.18*(noise(p.xz*.19)-.5))-.92);
            let rubber=(1.-smoothstep(.06,.32,track))*(.4+aggregate)*smoothstep(.19,.62,wetness);
            let repair=noise(p.xz*vec2f(.65,.39))+.042*(aggregate-.5);
            let repair_area=smoothstep(.70,.74,repair);
            let seam=(1.-smoothstep(.003,.019,abs(repair-.72)))*(1.-smoothstep(9.,25.,d));
            c*=1.-wear*(.19*rubber+.18*repair_area+.32*seam);
        }
        emit+=light_color*vis*pow(spec,mix(86.,16.,roughness))*(.12-.094*roughness);
        if cam.options.x>.5 {
            let screen_uv=i.clip.xy/cam.screen.xy;
            let distort=(vec2f(grain3-.5,aggregate-.5)*vec2f(.005,.025)+n.xz*.014)*(1.-film*.85);
            let image=textureSampleLevel(water,filtering,screen_uv+distort,0.);
            let reflected=image.rgb+sky_color(reflection)*(1.-image.a);
            let amount=dot(cam.reflections.rgb,vec3f(1.,fresnel,film*film));
            emit+=reflected*amount*select(1.,.53,granite);
            emit+=light_color*pow(spec,128.)*vis*(.033+film*.85);
        } else {
            emit+=vec3f(.055,.078,.115)*fresnel+pow(spec,32.)*direct*.16;
        }
    }
    if pavement {
        let slab=textureSampleGrad(atlas,tiles,uv,1,du,dv);
        c*=slab.rgb*cam.paving.rgb*(.93+.15*noise(p.xz*1.1));
        emit+=vec3f(.018,.021,.027)*(fresnel+pow(spec,36.)*direct)*(2.-roughness);
    }
    if wall {
        let finish=facade(i.uv,base,mat,dx,dy);
        // Die zweite Schicht verschiebt sich nur hinter der Glasmaske.
        if detail>0. && d<48. && finish.a>0. {
            let along=vec2f(dot(dir,cross(vec3f(0.,1.,0.),face)),dir.y);
            let shift=along*detail*(1.-smoothstep(18.,48.,d))/max(.35,facing);
            let behind=textureSampleGrad(atlas,tiles,i.uv*vec2f(1.,-1.)+shift,facade_layer(base,mat),dx*vec2f(1.,-1.),dy*vec2f(1.,-1.));
            light*=mix(1.,.61+.39*behind.a,finish.a);
            emit+=behind.rgb*finish.a*.085;
        }
        let room=hash(floor(i.uv*vec2f(.5,1.))+base.xy*100.);
        c=finish.rgb*(.96+noise(p.xz*.6+p.y*.4)*.068+grain*.022);
        c*=1.-finish.a*(.10+.42*room);
        let lit_room=smoothstep(.85,.96,room);
        emit+=(vec3f(.30,.155,.052)*lit_room+glazing(reflect(dir,face),p)*(.15+.46*fresnel))*finish.a;
    }
    if mat==18u {
        let bark=noise(p.xz*17.+p.y*.81);
        c*=.81+.43*bark;
    }
    // Nur im Blickkorridor der Außenkamera nahe Äste und Blätter ausblenden.
    if cam.eye.y>4. && p.y>1.5 && (mat==8u || mat==6u || mat==18u) && d<10. {
        let center=length(i.clip.xy/cam.screen.xy-vec2f(.5,.53));
        let clear=1.-smoothstep(.24,.43,center);
        let fade=1.-smoothstep(1.7+6.6*clear,4.7+5.3*clear,d);
        if fade>.0 && fade>hash(floor(i.clip.xy)) {discard;}
    }
    if mat==8u || mat==6u {
        let leaf=textureSampleGrad(atlas,tiles,i.uv,7,dx,dy);
        if mat==8u && leaf.a<mix(.55,.38,smoothstep(7.,38.,d)) {discard;}
        let canopy=p.xz+p.y*vec2f(.36,.86);
        let leaves=mix(noise(canopy*12.),.5,smoothstep(8.,32.,d));
        c*=.69+.38*noise(canopy*1.6)+.28*leaves;
        let backlight=pow(max(0.,dot(sun,dir)),2.)*vis;
        light+=vec3f(.62,.49,.18)*(.22+.39*vis+backlight)*(1.-.6*facing);
        if mat==6u {c=mix(c,vec3f(.20,.29,.145),.42);}
        if mat==8u {
            let tone=mix(vec3f(1.04,1.,.88),vec3f(.87,.99,1.11),noise(p.xz*.19));
            c*=mix(leaf.rgb,vec3f(.87,.91,.78),.39)*tone*1.09;
            light+=vec3f(.085,.10,.065)*smoothstep(2.,11.,p.y);
        }
    }
    if mat==21u {
        let q=p.xz+vec2f(.57,-.83)*p.y;
        let grain=mix(noise(q*17.),.5,smoothstep(6.,22.,d));
        let clusters=noise(q*3.2)*.34+noise(q*.92)*.26;
        c*=.53+clusters+.38*grain;
        light+=vec3f(.09,.13,.06)*max(0.,dot(sun,dir))*vis;
    }
    if mat==20u {
        let grain=mix(noise(p.xz*4.3),.5,smoothstep(12.,46.,d));
        let rows=dot(p.xz,vec2f(1.37,.29));
        let furrow=sin(rows*6.283)*.095*(1.-smoothstep(15.,60.,d));
        c*=.77+.25*grain+.2*noise(p.xz*.19)+furrow;
    }
    if mat==19u {
        let grit=textureSampleGrad(atlas,tiles,p.xz*.21,0,dpdxGrass,dpdyGrass).rgb;
        c*=.62+.67*grit+.08*noise(p.xz*.4);
    }
    if mat==7u {
        let meadow=textureSampleGrad(atlas,tiles,p.xz*.29,10,dpdxGrass,dpdyGrass).rgb;
        let cover=noise(p.xz*.61)*.52+noise(p.xz*2.64)*.29+noise(p.xz*8.92)*.19;
        let dry=smoothstep(.55,.85,cover);
        let tint=mix(vec3f(.63,.70,.64),vec3f(.99,.83,.80),dry);
        c=mix(c,meadow,.86)*tint*(.81+.38*cover);
    }
    if mat==4u {
        emit+=glazing(reflection,p)*(.22+.53*fresnel);
        if detail>0. {
            // Der Himmel erscheint vor allem bei flachem Blickwinkel im Glas.
            emit+=sky_color(reflection)*(.025+.14*fresnel)*smoothstep(-.05,.35,reflection.y);
        }
        emit+=light_color*pow(spec,240.)*vis*3.;
        c*=.73;
    }
    if mat==9u || mat==10u {
        let metal=mat==10u;
        // Raue Klarlackschicht: weiche Umgebung statt des positionsabhängigen
        // Fensterrasters. Die Sonne erscheint nur einmal im Glanzterm.
        let horizon=smoothstep(-.22,.42,reflection.y);
        let sky=mix(cam.sky.rgb*1.65,cam.sky.rgb*.86,smoothstep(.15,.95,reflection.y));
        let ground=mix(cam.ground.rgb*.48,cam.ground.rgb,smoothstep(-.8,.12,reflection.y));
        let gloss=mix(ground,sky,horizon);
        // Lokale, metrische UVs haften auch an gefederten und drehenden Teilen.
        // Unbelegte UVs lassen den Lack sauber. Feine Streifen in der Ferne ausblenden.
        var sheen=1.;
        if cam.boarding.w>0. && any(i.uv!=vec2f(0.)) {
            let footprint=max(length(dx),length(dy));
            let fine=1.-smoothstep(.015,.09,footprint);
            let mottling=noise(i.uv*2.7)*.65+noise(i.uv*8.6)*.35;
            let streaks=noise(i.uv*vec2f(31.,1.8));
            let wash=mix(mottling,streaks,.46*fine);
            let splash=1.-smoothstep(.31,.67+.62*mottling,i.uv.y);
            let film=smoothstep(.33,.86,wash)*(.32+.44*splash)+.19*splash;
            let sediment=smoothstep(.42,.77,mottling)*smoothstep(.72,.99,abs(normal.y));
            let dust=min(.72,cam.boarding.w*(film+.78*sediment));
            c=mix(c,vec3f(.43,.384,.323),dust);
            sheen-=dust*.86;
        }
        emit+=sheen*gloss*(.056+fresnel*.55)*select(1.,1.7,metal);
        let exponent=select(64.,116.,metal);
        emit+=sheen*light_color*pow(clamp(spec,0.,1.),exponent)*vis*1.28;
        light+=vec3f(.085,.085,.075);
    }
    if cam.boarding.w>0. && d<55. && (pavement || wall || (mat==0u && p.y<.85)) {
        let grime=cam.boarding.w*(1.-smoothstep(27.,55.,d));
        let stain=noise(p.xz*.82)*.65+noise(p.xz*4.9)*.35;
        let runoff=noise(p.xz*8.+p.y*.18);
        let splash=1.-smoothstep(.08,.38+stain*.91,p.y);
        let dirt=smoothstep(.46,.79,stain+.14*(runoff-.5))*splash;
        c*=1.-grime*(dirt*vec3f(.28,.31,.36)+.11*splash*runoff);
    }
    // Materialfarben sind als sRGB kodiert. Alle Summen ab hier sind linear.
    var lit=c*c*light+emit;
    if mat==1u {lit=base*base*(.87+1.9*max(base.r,base.g));}
    if drivable {lit=stop_area(lit,p.xz,d);}
    let haze=1.-exp(-cam.daylight.w*d*d);
    let forward_light=pow(max(0.,dot(dir,sun)),4.);
    let air=vec3f(.46,.59,.77)+forward_light*vec3f(.69,.39,.165);
    lit=mix(lit,air,haze);
    let start=.75*cam.options.w;
    if d>start {lit=mix(lit,sky_color(dir),smoothstep(start,cam.options.w,d));}
    return vec4f(lit,d);
}

@fragment fn pixel(i:Pixel)->@location(0) vec4f {return surface(i);}

// Das Android-Tablet-Profil berechnet die Tonwerte in 3D-Auflösung.
fn mobile_grade(color:vec3f)->vec4f {
    let c=max(color,vec3f(0.));
    let film=c*(2.51*c+.03)/(c*(2.43*c+.59)+.14);
    return vec4f(sqrt(clamp(film,vec3f(0.),vec3f(1.))),1.);
}

fn mobile_sky_color(height:f32)->vec3f {
    return mix(vec3f(.91,.97,1.08),vec3f(.13,.36,.67),sqrt(clamp(height,0.,1.)));
}

@fragment fn sky_mobile(s:Sky)->@location(0) vec4f {
    return mobile_grade(mobile_sky_color(normalize(s.ray).y));
}

// Ohne dynamische Schatten kann die Beleuchtung schon an den Eckpunkten
// berechnet werden. Für die Fassade reicht dann die Fenstertextur mit Wandfarbe.
struct TabletPixel {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) color:u32,
    @location(2) light:vec3f,
    @location(3) air_or_ground:vec3f,
    @location(4) @interpolate(flat) layer:i32
}
@vertex fn vertex_tablet(@location(0) p:vec3f,@location(1) normal:vec3f,
        @location(2) color:u32,@location(3) uv:vec2f)->TabletPixel {
    let offset=p-cam.eye.xyz;
    let mat=color>>24u;
    let base=unpack4x8unorm(color).bgr;
    var clip=cam.vp*vec4f(offset,1.);
    if mat==14u && cam.sun.w==0. {clip=vec4f(0.,0.,-1.,1.);}
    let n=normalize(normal);
    let face=select(n,-n,dot(n,offset)>0.);
    let ambient=mix(cam.ground.rgb,cam.sky.rgb,face.y*.5+.5);
    var light=ambient+cam.daylight.rgb*max(dot(face,cam.sun.xyz),0.);
    if mat==1u {light=vec3f(.87+1.9*max(base.r,base.g));}

    // Straßen und Gehsteige können kilometerlange Dreiecke enthalten.
    // Die Entfernung zum Auge dort erst am sichtbaren Bodenpunkt bestimmen.
    if mat==2u || mat==16u || mat==3u || mat==15u {
        let road=select(cam.granite.rgb,cam.asphalt.rgb,mat==2u);
        let tint=select(road,base*cam.paving.rgb,mat==3u || mat==15u);
        return TabletPixel(clip,tile_uv(p.xz,mat),color,tint*tint*light,p,select(1,0,mat==2u));
    }

    var extra=vec3f(0.);
    if mat==4u || mat==9u || mat==10u {
        extra=vec3f(.12,.17,.22)*(.35+.65*max(face.y,0.));
    }
    let d=length(offset);
    let fog=1.-exp(-cam.daylight.w*dot(offset,offset));
    let fade=smoothstep(.75*cam.options.w,cam.options.w,d);
    let air=mix(mix(extra,vec3f(.46,.59,.77),fog),mobile_sky_color(offset.y/max(d,.01)),fade);
    light*=(1.-fog)*(1.-fade);
    if mat==5u || mat==13u {
        return TabletPixel(clip,uv*vec2f(1.,-1.),color,light,air,facade_layer(base,mat));
    }
    if mat==17u {return TabletPixel(clip,uv,color,light,air,9);}
    if mat==8u {return TabletPixel(clip,uv,color,base*base*light,air,7);}
    let solid=mobile_grade(base*base*light+air);
    return TabletPixel(clip,uv,color,solid.rgb,air,-1);
}

@fragment fn pixel_tablet(i:TabletPixel)->@location(0) vec4f {
    let dx=dpdx(i.uv);
    let dy=dpdy(i.uv);
    if i.layer<0 {return vec4f(i.light,1.);}
    let tex=textureSampleGrad(atlas,tiles,i.uv,i.layer,dx,dy);
    if i.layer<2 {
        let mat=i.color>>24u;
        let p=i.air_or_ground;
        let offset=p-cam.eye.xyz;
        let d=length(offset);
        var lit=tex.rgb*tex.rgb*i.light;
        if mat==2u || mat==16u {lit=stop_area(lit,p.xz,d);}
        let fog=1.-exp(-cam.daylight.w*dot(offset,offset));
        lit=mix(lit,vec3f(.46,.59,.77),fog);
        return mobile_grade(mix(lit,mobile_sky_color(offset.y/max(d,.01)),
            smoothstep(.75*cam.options.w,cam.options.w,d)));
    }
    var color=tex.rgb;
    if i.layer==7 {
        if tex.a<.49 {discard;}
    }else{
        let base=unpack4x8unorm(i.color).bgr;
        let gray=dot(tex.rgb,vec3f(.28,.61,.11));
        color=mix(base*.92,mix(tex.rgb,gray*base,.44),tex.a);
    }
    return mobile_grade(color*color*i.light+i.air_or_ground);
}

@fragment fn pixel_mobile(i:Pixel)->@location(0) vec4f {
    let mat=i.color>>24u;
    let base=unpack4x8unorm(i.color).bgr;
    let p=i.pos;
    let tile=tile_uv(p.xz,mat);
    let d_uv_x=dpdx(i.uv);
    let d_uv_y=dpdy(i.uv);
    let d_tile_x=dpdx(tile);
    let d_tile_y=dpdy(tile);
    let road=mat==2u || mat==16u;
    let paving=mat==3u || mat==15u;
    var color=base;
    if mat==17u {color=textureSampleGrad(atlas,tiles,i.uv,9,d_uv_x,d_uv_y).rgb;} else if road || paving {
        let surface=textureSampleGrad(atlas,tiles,tile,select(1,0,mat==2u),d_tile_x,d_tile_y).rgb;
        color=surface*select(cam.granite.rgb,cam.asphalt.rgb,mat==2u);
        if paving {color=base*surface*cam.paving.rgb;}
    } else if mat==5u || mat==13u {
        color=facade(i.uv,base,mat,d_uv_x,d_uv_y).rgb;
    } else if mat==8u {
        let leaves=textureSampleGrad(atlas,tiles,i.uv,7,d_uv_x,d_uv_y);
        if leaves.a<.49 {discard;}
        color*=leaves.rgb;
    } else if mat==14u && cam.sun.w==0. {
        discard;
    }

    let offset=p-cam.eye.xyz;
    let distance_to_eye=length(offset);
    let normal=normalize(i.normal);
    let face=select(normal,-normal,dot(normal,offset)>0.);
    let sun=max(dot(face,cam.sun.xyz),0.);
    let ambient=mix(cam.ground.rgb,cam.sky.rgb,face.y*.5+.5);
    let direct=cam.daylight.rgb*sun*light_level(p,face);
    var lit=color*color*(ambient+direct);
    if mat==1u {lit=base*base*(.87+1.9*max(base.r,base.g));}
    if mat==4u || mat==9u || mat==10u {
        lit+=vec3f(.12,.17,.22)*(.35+.65*max(face.y,0.));
    }
    if road {lit=stop_area(lit,p.xz,distance_to_eye);}
    let haze=1.-exp(-cam.daylight.w*dot(offset,offset));
    lit=mix(lit,vec3f(.46,.59,.77),haze);
    return mobile_grade(mix(lit,mobile_sky_color(offset.y/max(distance_to_eye,.01)),
        smoothstep(.75*cam.options.w,cam.options.w,distance_to_eye)));
}

struct Temporal { @location(0) hdr:vec4f, @location(1) velocity:vec2f }
fn velocity(clip:vec4f, previous:vec4f)->vec2f {
    let before=(previous.xy/max(previous.w,.001)*vec2f(.5,-.5)+.5)*cam.screen.xy;
    return clamp(before-clip.xy+cam.screen.zw,-cam.screen.xy,cam.screen.xy);
}
@fragment fn pixel_temporal(i:Pixel)->Temporal {
    return Temporal(surface(i),velocity(i.clip,i.previous));
}
@fragment fn sky_temporal(i:Sky)->Temporal {
    return Temporal(vec4f(sky_color(normalize(i.ray)),cam.options.w),velocity(i.pos,cam.prev*vec4f(i.ray,0.)));
}
@fragment fn mirror_pixel(i:Pixel)->@location(0) vec4f{
    // Ableitungen vor dem Verwerfen von Fragmenten für die anisotrope Filterung.
    let dx=dpdx(i.uv);
    let dy=dpdy(i.uv);
    let mat=i.color>>24u;
    let drivable=mat==2u || mat==16u;
    if i.pos.y<=.03 || drivable || mat==3u || mat==7u {discard;}
    if mat==8u && leaf_mask(i.uv,i.pos)<0. {discard;}
    var c=unpack4x8unorm(i.color).bgr;
    if mat==5u || mat==13u { c=facade(i.uv,c,mat,dx,dy).rgb; }
    let light=.42+.89*abs(dot(cam.sun.xyz,i.normal));
    let d=distance(cam.eye.xyz,vec3f(i.pos.x,-i.pos.y,i.pos.z));
    let fade=1.-smoothstep(.75*cam.options.w,cam.options.w,d);
    return vec4f(c*c*select(light,2.75,mat==1u),1.)*fade;
}
