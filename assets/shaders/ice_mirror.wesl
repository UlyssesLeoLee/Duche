import bevy_pbr::render::{
 pbr_fragment::pbr_input_from_standard_material,
 forward_io::{VertexOutput,FragmentOutput},
 pbr_functions::{alpha_discard,apply_pbr_lighting,main_pass_post_lighting_processing},
};
struct ReflectionData {
 centers: array<vec4<f32>,10>,
 axes: array<vec4<f32>,10>,
 boosts: array<vec4<f32>,10>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> reflections: ReflectionData;
fn box_hit(origin: vec3<f32>,direction: vec3<f32>,half_size: vec3<f32>) -> f32 {
 let safe = select(vec3<f32>(0.0001),direction,abs(direction)>vec3<f32>(0.0001));
 let a=(-half_size-origin)/safe;
 let b=(half_size-origin)/safe;
 let near=min(a,b);
 let far=max(a,b);
 let t=max(max(near.x,near.y),near.z);
 let end=min(min(far.x,far.y),far.z);
 return select(10000.0,max(t,0.02),end>=max(t,0.02));
}
@fragment
fn fragment(in:VertexOutput,@builtin(front_facing) front:bool)->FragmentOutput {
 var p=pbr_input_from_standard_material(in,front);
 p.material.base_color=alpha_discard(p.material.flags,p.material.alpha_cutoff,p.material.base_color);
 let w=p.world_position.xyz;
 let micro=vec3<f32>(sin(w.x*2.1+w.z*0.9)*0.002,0.0,cos(w.z*1.7-w.x*0.7)*0.002);
 p.N=normalize(p.N+micro);
 let ray=reflect(-p.V,p.N);
 let origin=w+p.N*0.025;
 var nearest=10000.0;
 var mirrored=vec3<f32>(0.0);
 for(var i=0u;i<10u;i=i+1u){
  let c=reflections.centers[i];
  let axis=reflections.axes[i];
  let f=normalize(vec3<f32>(axis.x,axis.y,axis.z));
  let right=normalize(cross(f,vec3<f32>(0.0,1.0,0.0)));
  let up=normalize(cross(right,f));
  let rel=origin-c.xyz;
  let o=vec3<f32>(dot(rel,right),dot(rel,up),dot(rel,f));
  let v=vec3<f32>(dot(ray,right),dot(ray,up),dot(ray,f));
  let scale=axis.w;
  let body=box_hit(o,v,vec3<f32>(1.08,0.40,2.02)*scale);
  let glass=box_hit(o-vec3<f32>(0.0,0.61*scale,-0.12*scale),v,vec3<f32>(0.82,0.35,1.13)*scale);
  let tail=box_hit(o-vec3<f32>(0.0,0.05,-2.20*scale),v,vec3<f32>(0.82,0.10,0.11)*scale);
  let jet=box_hit(o-vec3<f32>(0.0,0.02,-3.0*scale),v,vec3<f32>(0.50,0.13,0.80)*scale);
  var t=min(body,min(glass,tail));
  var color=select(vec3<f32>(0.80,0.075,0.035),vec3<f32>(0.025,0.40,0.88),c.w<0.5);
  if glass<body && glass<tail {color=vec3<f32>(0.025,0.06,0.11);}
  if tail<body && tail<glass {color=vec3<f32>(2.2,0.09,0.03);}
  if reflections.boosts[i].x>0.5 && jet<t {t=jet;color=select(vec3<f32>(2.7,0.45,0.05),vec3<f32>(0.10,1.6,3.5),c.w<0.5);}
  if t<nearest && t<30.0 {nearest=t;mirrored=color;}
 }
 var out:FragmentOutput;
 out.color=apply_pbr_lighting(p);
 let fresnel=0.12+0.78*pow(1.0-max(dot(p.N,p.V),0.0),3.0);
 if nearest<30.0 {
  let blend=clamp((0.36+fresnel)*exp(-nearest*0.045),0.0,0.82);
  out.color=vec4<f32>(mix(out.color.rgb,mirrored*(0.7+0.6*fresnel),blend),out.color.a);
 }
 // Long specular streaks from the illuminated stadium rim, aligned with reflection ray.
 let radial=length(w.xz);
 let angle=atan2(ray.z,ray.x);
 let stripes=pow(max(cos(angle*10.0),0.0),100.0);
 let band=exp(-pow((ray.y-0.16)*6.0,2.0));
 let shine=stripes*band*(0.25+fresnel)*smoothstep(3.0,25.0,radial);
 out.color=vec4<f32>(out.color.rgb+vec3<f32>(0.25,0.62,1.0)*shine*0.65,out.color.a);
 out.color=main_pass_post_lighting_processing(p,out.color);
 return out;
}
