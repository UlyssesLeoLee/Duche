import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
};
@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
struct InkUniform { steps: u32 }
@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> ink: InkUniform;
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var p = pbr_input_from_standard_material(in,is_front);
    p.material.base_color = alpha_discard(p.material.flags,p.material.alpha_cutoff,p.material.base_color);
    var out: FragmentOutput;
@if(PREPASS_PIPELINE) {
    out = deferred_output(in,p);
} @else {
    out.color = apply_pbr_lighting(p);
    let rgb = max(out.color.rgb,vec3<f32>(0.0));
    let luma = max(dot(rgb,vec3<f32>(0.2126,0.7152,0.0722)),0.001);
    let n = f32(ink.steps);
    let band = max(0.06, floor(luma*n+0.5)/n);
    let dots = length(fract(in.position.xy / 5.0)-vec2<f32>(0.5));
    let pattern = select(1.0,0.72, dots < 0.24 && luma < 0.42);
    let toon = rgb * clamp(band/luma,0.50,2.0) * pattern;
    out.color = vec4<f32>(toon,out.color.a);
    out.color = main_pass_post_lighting_processing(p,out.color);
}
    return out;
}
