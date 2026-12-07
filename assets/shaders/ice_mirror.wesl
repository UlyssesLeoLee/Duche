import bevy_pbr::render::{
 pbr_fragment::pbr_input_from_standard_material,
 forward_io::{VertexOutput,FragmentOutput},
 pbr_functions::{alpha_discard,apply_pbr_lighting,main_pass_post_lighting_processing},
};
struct ReflectionData { centers: array<vec4<f32>,10>, axes: array<vec4<f32>,10>, boosts: array<vec4<f32>,10>, }
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> reflections: ReflectionData;
// Analytic ellipsoid intersection returns near distance and a continuous silhouette weight.
// Proxy mesh is not an exact reflection of the rendered car surface.
fn ellipsoid_hit(origin:vec3<f32>,ray:vec3<f32>,radius:vec3<f32>)->vec2<f32>{
 let o=origin/radius;let d=ray/radius;let a=dot(d,d);let b=dot(o,d);let c=dot(o,o)-1.0;
 let disc=b*b-a*c;let t=(-b-sqrt(max(disc,0.0)))/max(a,0.0001);
 let weight=smoothstep(0.0,0.24,disc/max(a,0.0001));
 return select(vec2<f32>(10000.0,0.0),vec2<f32>(t,weight),disc>0.0&&t>0.02);
}
@fragment
fn fragment(in:VertexOutput,@builtin(front_facing) front:bool)->FragmentOutput {
 var p=pbr_input_from_standard_material(in,front);
 p.material.base_color=alpha_discard(p.material.flags,p.material.alpha_cutoff,p.material.base_color);
 let w=p.world_position.xyz;let r=length(w.xz);let theta=atan2(w.z,w.x);
 let micro=vec3<f32>(sin(w.x*1.7+w.z*0.37)*0.009+sin(w.z*5.3)*0.003,0.0,cos(w.z*1.4-w.x*0.6)*0.009);
 p.N=normalize(p.N+micro);let ray=reflect(-p.V,p.N);let origin=w+p.N*0.035;
 var nearest=10000.0;var mirror_color=vec3<f32>(0.0);var reflection_weight=0.0;var contact=0.0;
 for(var i=0u;i<10u;i=i+1u){
  let c=reflections.centers[i];let axis=reflections.axes[i];
  let f=normalize(axis.xyz+vec3<f32>(0.000001,0.0,0.000001));
  let right=normalize(cross(f,vec3<f32>(0.0,1.0,0.0)));let up=normalize(cross(right,f));
  let rel=origin-c.xyz;if dot(rel,rel)>784.0{continue;}let o=vec3<f32>(dot(rel,right),dot(rel,up),dot(rel,f));let v=vec3<f32>(dot(ray,right),dot(ray,up),dot(ray,f));let s=max(axis.w,0.1);
  let shadow=exp(-pow(abs(o.x)/(1.22*s+0.01),4.0)-pow(abs(o.z)/(2.2*s+0.01),4.0));contact=max(contact,shadow*0.38);
  // Broad phase: a bounding ellipsoid excludes rays far from any reflected car.
  let broad=ellipsoid_hit(o-vec3<f32>(0.0,0.35*s,-0.30*s),v,vec3<f32>(2.1,2.1,4.1)*s);
  if broad.x>9999.0 && length(o)>4.5*s{continue;}
  let body=ellipsoid_hit(o,v,vec3<f32>(1.15,0.45,2.27)*s);
  let roof=ellipsoid_hit(o-vec3<f32>(0.0,0.54*s,-0.10*s),v,vec3<f32>(0.83,0.48,1.28)*s);
  var best=body;var col=select(vec3<f32>(0.52,0.032,0.024),vec3<f32>(0.025,0.20,0.58),c.w<0.5);
  if roof.x<best.x{best=roof;col=vec3<f32>(0.019,0.046,0.085);}
  for(var j=0u;j<4u;j=j+1u){
   let x=select(-0.98,0.98,j%2u==0u)*s;let z=select(-1.34,1.34,j<2u)*s;
   let tire=ellipsoid_hit(o-vec3<f32>(x,-0.24*s,z),v,vec3<f32>(0.27,0.45,0.46)*s);
   if tire.x<best.x{best=tire;col=vec3<f32>(0.015,0.022,0.04);}
  }
  for(var j=0u;j<2u;j=j+1u){
   let x=select(-0.68,0.68,j==0u)*s;
   let tail=ellipsoid_hit(o-vec3<f32>(x,0.07*s,-2.07*s),v,vec3<f32>(0.29,0.09,0.13)*s);
   if tail.x<best.x{best=tail;col=vec3<f32>(1.25,0.025,0.012);}
   let jet=ellipsoid_hit(o-vec3<f32>(x,-0.03*s,-2.80*s),v,vec3<f32>(0.16,0.16,0.79)*s);
   if reflections.boosts[i].x>0.5&&jet.x<best.x{best=jet;col=select(vec3<f32>(1.7,0.24,0.04),vec3<f32>(0.03,0.85,2.5),c.w<0.5);}
  }
  if best.x<nearest&&best.x<24.0{nearest=best.x;mirror_color=col;reflection_weight=best.y;}
 }
 var out:FragmentOutput;out.color=apply_pbr_lighting(p);
 let fresnel=0.08+0.90*pow(1.0-clamp(dot(p.N,p.V),0.0,1.0),3.0);
 // The reflected sky and arena light arrays create long sweeping highlights on the continuous slope.
 let a=atan2(ray.z,ray.x);
 let panels=pow(max(cos(a*10.0),0.0),36.0);
 let band=exp(-pow(abs(ray.y-0.18)*4.5,2.0));
 let wide=pow(max(cos(a*3.0+0.4),0.0),6.0);
 let specular=panels*band*(0.36+fresnel)*smoothstep(3.0,25.0,r);
 let sweep=wide*exp(-pow(abs(ray.y-0.43)*2.4,2.0));
 let depth=smoothstep(5.0,34.0,r);
 let vein=abs(sin(theta*13.0+r*0.28+sin(theta*8.0)*0.26));
 let crack=(1.0-smoothstep(0.009,0.035,vein))*smoothstep(8.0,18.0,r);
 let fine=1.0-smoothstep(0.005,0.021,abs(sin(w.x*1.93+w.z*0.39+sin(w.z*0.4)*0.3)));
 let pale=vec3<f32>(0.055,0.16,0.30)+vec3<f32>(0.052,0.12,0.18)*depth;
 let lit=out.color.rgb*0.58+pale*(0.53+sweep*0.52);
 let ice=lit+vec3<f32>(0.19,0.48,0.83)*specular*1.4+vec3<f32>(0.10,0.22,0.31)*crack*0.48+vec3<f32>(0.02,0.04,0.05)*fine;
 var rgb=ice*(1.0-contact);
 if nearest<24.0{let weight=clamp((0.19+fresnel*0.56)*exp(-nearest*0.065)*reflection_weight,0.0,0.68);rgb=mix(rgb,mirror_color*(0.67+0.32*fresnel),weight);}
 out.color=vec4<f32>(rgb,out.color.a);
 out.color=main_pass_post_lighting_processing(p,out.color);return out;
}
