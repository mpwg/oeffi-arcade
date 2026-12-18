// SPDX-License-Identifier: GPL-3.0-or-later
struct Camera {
    vp:mat4x4f, inv:mat4x4f, light:mat4x4f, eye:vec4f, sun:vec4f,
    stop:vec4f, zone:vec4f, prev:mat4x4f, screen:vec4f, options:vec4f
}
@group(0) @binding(0) var<uniform> cam:Camera;
@group(0) @binding(1) var depth:texture_depth_2d;
@group(0) @binding(2) var shadows:sampler_comparison;

@group(0) @binding(3) var water:texture_2d<f32>;
@group(0) @binding(4) var filtering:sampler;

struct Pixel {
    @builtin(position) clip:vec4f,
    @location(0) pos:vec3f,
    @location(1) normal:vec3f,
    @location(2) @interpolate(flat) color:u32,
    @location(3) uv:vec2f,
    @location(4) previous:vec4f
}
@vertex fn shadow_depth(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) color:u32,@location(3) uv:vec2f)->Pixel {
    return Pixel(cam.light*vec4f(p,1.),p,n,color,uv,vec4f(0.));
}
@fragment fn cutout(i:Pixel) {
    if i.color>>24u==8u && leaf_mask(i.uv,i.pos)<0. {discard;}
}
@vertex fn vertex(@location(0) p:vec3f,@location(1) normal:vec3f,@location(2) color:u32,@location(3) uv:vec2f)->Pixel {
    var o:Pixel;
    o.clip=cam.vp*vec4f(p-cam.eye.xyz,1.);
    o.pos=p; o.normal=normal; o.color=color; o.uv=uv;
    o.previous=cam.prev*vec4f(p-cam.eye.xyz,1.);
    return o;
}
@vertex fn moving(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) color:u32,@location(3) uv:vec2f,@location(4) old:vec3f)->Pixel {
    return Pixel(cam.vp*vec4f(p-cam.eye.xyz,1.),p,n,color,uv,cam.prev*vec4f(old-cam.eye.xyz,1.));
}
@vertex fn mirror(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) color:u32,@location(3) uv:vec2f)->Pixel {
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
// Überlappende Blattbüschel mit gezacktem Außenrand und Lichtlücken.
fn leaf_mask(uv:vec2f,p:vec3f)->f32{
    let t=(uv-.5)*2.;
    let basis=uv*10.+vec2f(p.x+p.z,p.y)*5.;
    let detail=basis+.26*vec2f(sin(basis.y*1.72),cos(basis.x*1.33));
    let seed=hash(floor(detail));
    let local=fract(detail)-.5;
    let v=vec2f(seed-.5,.2);
    let axis=normalize(v);
    let leaf=length(vec2f(dot(local,axis)*.8,dot(local,vec2f(-axis.y,axis.x))*1.36));
    let edge=1.04-length(t)+.34*(noise(uv*7.)-.5)+.2*(seed-.5);
    return min(edge,.34+seed*.25-leaf);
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
@vertex fn sky_vertex(@builtin(vertex_index) n:u32)->Sky{
    let p=vec4f(f32(n&1u)*4.-1., f32(n>>1u)*4.-1.,1.,1.);
    let r=cam.inv*p;
    return Sky(p,r.xyz);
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
// Helle Putzfassaden mit profilierten Gewänden, Sprossen, Sims und Jalousien.
fn house(uv:vec2f,p:vec3f,stone:vec3f,dir:vec3f)->vec3f{
    let tile=fract(uv);
    let x=abs(tile.x-.5);
    let y=tile.y;
    let seed=hash(floor(uv)+floor(p.xz/7.));
    let frame=stone*.36+vec3f(.61,.59,.56);
    var c=stone*(.87+.13*smoothstep(0.,.11,1.-y));
    if y<.032 {c=frame;}
    if x<.341 && y>.117 && y<.888 {
        c=frame;
        if x>.31 || y<.147 || y>.859 {c=stone*.78;}
        if x<.263 && y>.18 && y<.818{
            let glint=smoothstep(-.05,.26,-dir.y+.04*seed);
            c=mix(vec3f(.12,.16,.19),vec3f(.39,.5,.61),glint)*(.78+seed*.46);
            if seed>.91 {c=vec3f(.54,.42,.3);}
            if seed<.31 && y>.45+seed {c=vec3f(.68,.65,.59)*(.91+.09*sin(y*190.));}
            if x<.012 || abs(y-.63)<.012 || abs(x-.22)<.009 {c=frame*.85;}
            if x>.242 || y>.79 || y<.196 {c=vec3f(.19,.18,.16);}
        }
    }
    if x<.39 && abs(y-.135)<.028 {c=frame*select(.68,1.08,y>.13);}
    if x<.375 && abs(y-.88)<.035 {c=frame*select(.72,1.06,y>.88);}
    if x<.3 && (y<.09 || y>.965) {c*=.89;}
    return c;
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
    let paint=mix(vec3f(1.65,.58,.018),vec3f(.022,1.24,.205),cam.zone.z);
    let feather=clamp(distance_to_eye*.001,.015,.1);
    let band=1.-smoothstep(.15-feather,.15+feather,edge);
    let stripe=remaining.y<.85 && fract((q.x-q.y)*1.5)<.48;
    let tick=remaining.x<.42 && fract(q.y*.5)<.1;
    var coverage=select(.3,.78,stripe || tick);
    // In Fahrtrichtung strecken, damit das H aus flachem Blickwinkel lesbar bleibt.
    let mark=q*vec2f(1.,.51);
    let circle=abs(length(mark)-1.21);
    let leg=max(abs(mark.x-.47)-.13,mark.y-.73);
    let bar=max(mark.x-.47,mark.y-.116);
    let symbol=min(circle-.078,min(leg,bar));
    coverage=max(coverage,1.-smoothstep(-feather,feather,symbol));
    return mix(road,paint,max(band,coverage));
}

fn glazing(r:vec3f, p:vec3f)->vec3f{
    let uv=vec2f(atan2(r.x,r.z)*13.4+p.x*.041, r.y*14.5+p.y*.055);
    let bay=abs(fract(uv)-.5);
    let line=smoothstep(.28,.31,bay.x)+smoothstep(.29,.32,bay.y);
    let reflection=mix(vec3f(.039,.069,.096),vec3f(.123,.159,.186),min(line,1.));
    let top=smoothstep(.19,.21,r.y-.095*hash(vec2f(floor(uv.x/5.),0.)));
    return mix(reflection,sky_color(r),top);
}

fn surface(i:Pixel)->vec4f {
    let mat=i.color>>24u;
    if mat==14u && cam.options.z==0. {discard;}
    let base=unpack4x8unorm(i.color).bgr;
    var c=base;
    let p=i.pos;
    let dir=normalize(p-cam.eye.xyz);
    let d=distance(cam.eye.xyz,p);
    if d>=cam.options.w {discard;}
    let n=select(i.normal,-i.normal,dot(dir,i.normal)>0.);
    let sun=cam.sun.xyz;
    let vis=light_level(p,n);
    let direct=max(0.,dot(n,sun))*vis;
    let facing=clamp(-dot(dir,n),0.,1.);
    let fresnel=pow(1.-facing,4.);
    let reflection=reflect(dir,n);
    let half_vector=normalize(sun-dir);
    let spec=max(dot(n,half_vector),0.);
    let grain=(hash(floor(i.clip.xy))-.5);
    let light_color=vec3f(1.93,1.34,.79);
    let ambient=mix(vec3f(.24,.182,.153),vec3f(.38,.47,.61),n.y*.5+.5);
    let street=mix(vec3f(.76,.80,.85),vec3f(1.),smoothstep(0.,13.,p.y));
    var light=ambient*street+light_color*direct;
    var emit=vec3f(0.);
    if mat==2u {
        let grain3=noise(p.xz*35.);
        let aggregate=noise(p.xz*6.7);
        let wetness=noise(p.xz*.78)*.42+noise(p.xz*.24)*.46+aggregate*.12;
        let film=smoothstep(.36,.7,wetness);
        c*=.57+.20*aggregate+.20*(grain3-.5)-.16*film;
        let seam=fract((p.x+p.z*.34)*.153+aggregate*.002);
        if seam<.002 {c*=.59;}
        if cam.options.x>.5 {
            let uv=i.clip.xy/cam.screen.xy;
            let distort=vec2f(grain3-.5,aggregate-.5)*vec2f(.003,.02)*(1.-film*.85);
            let image=textureSampleLevel(water,filtering,uv+distort,0.);
            let sky=sky_color(reflection);
            let reflected= image.rgb+sky*(1.-image.a);
            let amount=.027+fresnel*.29+film*film*.215;
            emit+=reflected*amount;
            emit+=light_color*pow(spec,128.)*vis*(.1+film*1.5);
        } else {
            emit+=vec3f(.19,.23,.3)*fresnel+pow(spec,32.)*direct*.34;
        }
    }
    if mat==3u {
        let slab=p.xz*vec2f(1.56,2.77);
        let row=vec2f(slab.x+floor(slab.y)*.5,slab.y);
        let edge=abs(fract(row)-.5);
        let joint=smoothstep(.476,.50,max(edge.x,edge.y));
        c*=.675+.18*hash(floor(row))+.12*noise(p.xz*2.7)+grain*.04;
        c*=1.-joint*.3;
        emit+=vec3f(.073,.09,.116)*(fresnel+pow(spec,36.)*direct)*(1.-joint);
    }
    if mat==5u {
        c=house(i.uv,p,c,dir)*(.95+noise(p.xz*.6+p.y*.4)*.068+grain*.022);
        let tile=fract(i.uv);
        let x=abs(tile.x-.5);
        let y=tile.y;
        let room=hash(floor(i.uv)+floor(p.xz/12.));
        if x<.242 && x>.015 && abs(x-.22)>.012 && y>.196 && y<.79 && abs(y-.63)>.013 {
            if room>.86 {
                emit+=vec3f(.83,.415,.133)*(.46+.54*y);
            } else {
                emit+=glazing(reflection,p)*(.095+.44*fresnel);
            }
        }
    }
    if mat==13u {
        let q=abs(fract(i.uv)-.5);
        let seed=hash(floor(i.uv));
        if q.x<.418 && q.y<.33 {
            let frame=q.x>.39 || q.y>.302 || q.x<.013;
            c=select(vec3f(.16,.233,.292)*(.64+.5*seed),vec3f(.14,.16,.17),frame);
            if !frame { emit+=glazing(reflection,p)*(.175+.53*fresnel); }
        }
        if q.y>.48 {c*=.6;}
    }
    if mat==8u || mat==6u {
        if mat==8u && leaf_mask(i.uv,p)<0. {discard;}
        let uv=p.xz+p.y*vec2f(.36,.86);
        let leaves=noise(uv*16.);
        c*=.65+.35*noise(uv*2.)+.44*leaves;
        light+=vec3f(.44,.45,.11)*(1.-facing*.7)*(.45+vis+max(0.,dot(sun,dir)));
        if mat==8u {light+=vec3f(.28,.285,.10);}
    }
    if mat==7u {
        c*=.65+.48*noise(p.xz*1.35)+grain*.145;
    }
    if mat==4u {
        emit+=glazing(reflection,p)*(.16+.48*fresnel);
        emit+=light_color*pow(spec,240.)*vis*3.;
        c*=.73;
    }
    if mat==9u || mat==10u {
        let metal=mat==10u;
        let gloss=glazing(reflection,p);
        emit+=gloss*(.032+fresnel*.46)*select(1.,2.,metal);
        emit+=light_color*pow(spec,select(110.,210.,metal))*vis*2.2;
        light+=vec3f(.12,.12,.10);
    }
    // Materialfarben sind als sRGB kodiert. Alle Summen ab hier sind linear.
    var lit=c*c*light+emit;
    if mat==1u {lit=base*base*(.87+1.9*max(base.r,base.g));}
    if mat==2u {lit=stop_area(lit,p.xz,d);}
    let haze=1.-exp(-.000019*d*d);
    let forward_light=pow(max(0.,dot(dir,sun)),4.);
    let air=vec3f(.46,.59,.77)+forward_light*vec3f(.69,.39,.165);
    lit=mix(lit,air,haze);
    let start=.75*cam.options.w;
    if d>start {lit=mix(lit,sky_color(dir),smoothstep(start,cam.options.w,d));}
    return vec4f(lit,d);
}

@fragment fn pixel(i:Pixel)->@location(0) vec4f {return surface(i);}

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
    let mat=i.color>>24u;
    if i.pos.y<=.03 || mat==2u || mat==3u || mat==7u {discard;}
    if mat==8u && leaf_mask(i.uv,i.pos)<0. {discard;}
    var c=unpack4x8unorm(i.color).bgr;
    if mat==5u { c=house(i.uv,i.pos,c,vec3f(0.,-.1,1.)); }
    let light=.42+.89*abs(dot(cam.sun.xyz,i.normal));
    let d=distance(cam.eye.xyz,vec3f(i.pos.x,-i.pos.y,i.pos.z));
    let fade=1.-smoothstep(.75*cam.options.w,cam.options.w,d);
    return vec4f(c*c*select(light,2.75,mat==1u),1.)*fade;
}
