// SPDX-License-Identifier: GPL-3.0-or-later
@group(0) @binding(0) var source:texture_2d<f32>;
@group(0) @binding(1) var linear_sampler:sampler;
@group(0) @binding(2) var scene:texture_2d<f32>;
@group(0) @binding(3) var bright:texture_2d<f32>;
@group(0) @binding(4) var<uniform> camera:array<vec4f,22>;
struct Screen { @builtin(position) pos:vec4f, @location(0) uv:vec2f }
@vertex fn fullscreen(@builtin(vertex_index) n:u32)->Screen {
    let v=vec2f(f32(n&1u)*2.,f32(n>>1u)*2.);
    return Screen(vec4f(v*2.-1.,0.,1.),vec2f(v.x,1.-v.y));
}
fn grade(c:vec3f,uv:vec2f)->vec4f {
    let x=max(c,vec3f(0.));
    let film=(x*(2.51*x+.03))/(x*(2.43*x+.59)+.14);
    let vignette=1.-.33*dot(uv-.5,uv-.5);
    return vec4f(pow(clamp(film,vec3f(0.),vec3f(1.)),vec3f(.475))*vignette,1.);
}
@fragment fn portable(i:Screen)->@location(0) vec4f {
    return grade(textureSample(source,linear_sampler,i.uv).rgb,i.uv);
}
// Kleine helle Details auf ein Viertel der Kantenlänge reduzieren.
@fragment fn highlights(i:Screen)->@location(0) vec4f {
    let d=1./vec2f(textureDimensions(source));
    var total=vec3f(0.);
    for(var y=-1;y<=1;y+=2) {
        for(var x=-1;x<=1;x+=2) {
            let rgb=textureSampleLevel(source,linear_sampler,i.uv+vec2f(f32(x),f32(y))*d,0.).rgb;
            total+=max(rgb-.68,vec3f(0.))/(1.+.26*max(max(rgb.r,rgb.g),rgb.b));
        }
    }
    return vec4f(total*.25,1.);
}

@fragment fn cinema(i:Screen)->@location(0) vec4f {
    let uv=i.uv;
    let d=1./vec2f(textureDimensions(scene));
    // Die Tiefenwerte liegen vor der zeitlichen Rekonstruktion und folgen
    // daher noch dem Versatz des projizierten Bildes.
    let depth_uv=uv+camera[20].zw*d;
    let center=textureSampleLevel(scene,linear_sampler,depth_uv,0.);
    let rgb=textureSampleLevel(source,linear_sampler,uv,0.).rgb;
    let step=1./vec2f(textureDimensions(bright));
    var glow=vec3f(0.);
    for(var y=-1;y<=1;y++){
        for(var x=-1;x<=1;x++){
            let offset=vec2f(f32(x),f32(y));
            let weight=select(1.,2.,x==0)*select(1.,2.,y==0);
            glow+=textureSampleLevel(bright,linear_sampler,uv+offset*step,0.).rgb*weight;
        }
    }
    if camera[21].z==0. {return grade(rgb+glow*.011,uv);}
    var occ=0.;
    let reach=clamp(240./max(center.a,.5),3.,27.);
    for(var k=0;k<12;k++){
        let angle=f32(k)*2.39996;
        let v=vec2f(cos(angle),sin(angle))*(.16+.84*f32(k)/11.);
        let q=textureSampleLevel(scene,linear_sampler,depth_uv+v*d*reach,0.);
        let gap=center.a-q.a;
        occ+=smoothstep(.085,.35,gap)*(1.-smoothstep(.55,2.1,gap));
    }
    let ao=1.-occ*.037;
    return grade(rgb*ao+glow*.011,uv);
}
