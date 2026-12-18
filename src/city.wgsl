struct Camera {
    vp:mat4x4f, inv:mat4x4f, light:mat4x4f, eye:vec4f, sun:vec4f,
    stop:vec4f, zone:vec4f
}
@group(0) @binding(0) var<uniform> cam:Camera;
@group(0) @binding(1) var depth:texture_depth_2d;
@group(0) @binding(2) var shadows:sampler_comparison;

struct Pixel {
    @builtin(position) clip:vec4f,
    @location(0) pos:vec3f,
    @location(1) normal:vec3f,
    @location(2) @interpolate(flat) color:u32,
    @location(3) uv:vec2f
}
@vertex fn shadow_depth(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) color:u32,@location(3) uv:vec2f)->Pixel {
    return Pixel(cam.light*vec4f(p,1.),p,n,color,uv);
}
@fragment fn cutout(i:Pixel) {
    if i.color>>24u==8u && leaf_mask(i.uv,i.pos)<0. {discard;}
}
@vertex fn vertex(@location(0) p:vec3f,@location(1) normal:vec3f,@location(2) color:u32,@location(3) uv:vec2f)->Pixel {
    var o:Pixel;
    o.clip=cam.vp*vec4f(p,1.);
    o.pos=p; o.normal=normal; o.color=color; o.uv=uv;
    return o;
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
    let detail=uv*10.+vec2f(p.x+p.z,p.y)*5.;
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
    let ray=dir.xz/max(h+.09,.02)*2.8;
    let cloud=smoothstep(.57,.84,noise(ray)*.62+noise(ray*2.7)*.28+noise(ray*6.)*.1);
    let azure=mix(vec3f(.95,.92,.84),vec3f(.25,.55,.84),pow(h,.48));
    return mix(azure,vec3f(1.,.975,.96),.78*cloud)+vec3f(1.,.82,.52)*pow(max(dot(dir,cam.sun.xyz),0.),15.)*.5;
}
struct Sky { @builtin(position) pos:vec4f, @location(0) ray:vec3f }
@vertex fn sky_vertex(@builtin(vertex_index) n:u32)->Sky{
    let p=vec4f(f32(n&1u)*4.-1., f32(n>>1u)*4.-1.,1.,1.);
    let r=cam.inv*p;
    return Sky(p,r.xyz-cam.eye.xyz*r.w);
}
@fragment fn sky(s:Sky)->@location(0) vec4f{
    return vec4f(sky_color(normalize(s.ray)),1.);
}

fn light_level(p:vec3f,n:vec3f)->f32{
    let proj=cam.light*vec4f(p+n*.042,1.);
    let q=proj.xy*vec2f(.5,-.5)+.5;
    var visibility=0.;
    for(var i=-1;i<=1;i++){
        for(var j=-1;j<=1;j++){
            visibility+=textureSampleCompareLevel(depth,shadows,q+vec2f(f32(i),f32(j))*.00038,proj.z-.00036);
        }
    }
    let extent=max(abs(proj.x),abs(proj.y));
    return mix(visibility/9.,1.,smoothstep(.88,1.,extent));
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
    let paint=mix(vec3f(1.,.75,.12),vec3f(.15,.96,.58),cam.zone.z);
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

@fragment fn pixel(i:Pixel)->@location(0) vec4f{
    let mat=i.color>>24u;
    var c=unpack4x8unorm(i.color).bgr;
    let p=i.pos;
    let dir=normalize(p-cam.eye.xyz);
    let d=distance(cam.eye.xyz,p);
    let n=select(i.normal,-i.normal,dot(dir,i.normal)>0.);
    let sun=cam.sun.xyz;
    let direct=max(0.,dot(n,sun))*light_level(p,n);
    let grain=(hash(floor(i.clip.xy))-.5);
    if mat==2u {
        c*=.93+noise(p.xz*1.3)*.1+noise(p.xz*6.)*.07+grain*.135;
        let seam=fract((p.x+p.z*.34)*.153);
        if seam<.002 {c*=.81;}
    }
    if mat==3u {
        let paving=p.xz*vec2f(1.7,2.4);
        let slab=paving+vec2f(floor(paving.y)*.5,0.);
        c*=.85+.17*hash(floor(slab))+grain*.06;
        if min(fract(slab.x),fract(slab.y))<.035 {c*=.72;}
    }
    if mat==5u {
        c=house(i.uv,p,c,dir)*(.965+noise(p.xz*.6+p.y*.4)*.06+grain*.04);
    }
    if mat==13u {
        let q=abs(fract(i.uv)-.5);
        let seed=hash(floor(i.uv));
        if q.x<.418 && q.y<.33 {
            let frame=q.x>.39 || q.y>.302 || q.x<.013;
            let glass=mix(vec3f(.13,.21,.25),vec3f(.46,.59,.69),smoothstep(-.05,.35,-dir.y));
            c=select(glass*(.64+.5*seed),vec3f(.14,.16,.17),frame);
        }
        if q.y>.48 {c*=.6;}
    }
    if mat==8u {
        if leaf_mask(i.uv,p)<0. {discard;}
        c*=.81+noise(p.xz*4.2+p.y*3.)*.52;
    }
    if mat==6u {
        let uv=p.xz+p.y*vec2f(.36,.86);
        let clump=noise(uv*2.);
        let leaves=noise(uv*17.);
        c*=.53+.47*clump+.42*leaves+grain*.19;
        c+=vec3f(.12,.115,.038)*smoothstep(.66,.93,leaves);
    }
    if mat==7u {
        c*=.72+.35*noise(p.xz*1.35)+grain*.19;
    }
    c*=vec3f(.69,.745,.83)+.075*n.y+direct*vec3f(.52,.435,.307);
    if mat==4u{
        let r=reflect(dir,n);
        let fresnel=pow(1.-abs(dot(n,dir)),3.);
        let windows=fract(vec2f(atan2(r.x,r.z)*8.,r.y*8.));
        let bright=select(.13,.36,windows.x<.28 || windows.y<.33);
        let reflection=mix(vec3f(bright*.89,bright,bright*1.1),sky_color(r),smoothstep(.09,.4,r.y));
        c=mix(c,reflection,.28+.48*fresnel);
    }
    if mat==1u { c=unpack4x8unorm(i.color).bgr*1.1; }
    if mat==2u { c=stop_area(c,p.xz,d); }
    let fog=1.-exp(-.000022*d*d);
    c=mix(c,vec3f(.82,.845,.87),fog);
    return vec4f(c+grain*.009,1.);
}
