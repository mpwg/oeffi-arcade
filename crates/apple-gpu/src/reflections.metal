// SPDX-License-Identifier: AGPL-3.0-or-later
#include <metal_stdlib>
#include <metal_raytracing>
using namespace metal;
using namespace raytracing;

struct Camera { float4x4 inverse; float4 eye; float4 sun; };
struct Vertex { packed_float3 p; uint color; };

kernel void reflectStreet(primitive_acceleration_structure city [[buffer(0)]],
                          primitive_acceleration_structure objects [[buffer(1)]],
                          device const Vertex *street [[buffer(2)]],
                          device const Vertex *moving [[buffer(3)]],
                          constant Camera &cam [[buffer(4)]],
                          texture2d<half,access::write> target [[texture(0)]],
                          uint2 pixel [[thread_position_in_grid]]) {
    float2 uv = (float2(pixel)+0.5f)/float2(target.get_width(),target.get_height());
    float4 point = cam.inverse * float4(uv*float2(2,-2)+float2(-1,1),0.5f,1);
    float3 dir = normalize(point.xyz/point.w);
    half4 result = 0;
    // Erst am Auftreffpunkt auf der Straße beginnen. So verdeckt die
    // Fahrbahn selbst weder die Fassaden noch die beweglichen Fahrzeuge.
    float distance = cam.eye.y/max(0.00001f,-dir.y);
    if (distance > 0 && distance < cam.eye.w) {
        float3 origin = cam.eye.xyz+distance*dir;
        dir.y = -dir.y;
        ray r(origin,dir,0.02f,cam.eye.w-distance);
        intersector<triangle_data> tracer;
        tracer.assume_geometry_type(geometry_type::triangle);
        auto hit = tracer.intersect(r,city);
        auto dynamicHit = tracer.intersect(r,objects);
        bool mobile = dynamicHit.type != intersection_type::none &&
            (hit.type == intersection_type::none || dynamicHit.distance < hit.distance);
        if (mobile || hit.type != intersection_type::none) {
            uint index = mobile ? dynamicHit.primitive_id : hit.primitive_id;
            device const Vertex *v = (mobile ? moving : street) + index*3;
            float3 n = normalize(cross(float3(v[1].p)-float3(v[0].p),float3(v[2].p)-float3(v[0].p)));
            float3 color = unpack_unorm4x8_to_float(v->color).bgr;
            float light = (v->color>>24)==1 ? 2.75f : 0.42f+0.89f*abs(dot(n,cam.sun.xyz));
            float d = distance + (mobile ? dynamicHit.distance : hit.distance);
            result = half4(float4(color*color*light,1)*(1-smoothstep(cam.eye.w*0.75f,cam.eye.w,d)));
        }
    }
    target.write(result,pixel);
}
