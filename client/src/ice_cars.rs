//! Dedicated ice-racing bodies, built from longitudinal cross-sections.
use bevy::{prelude::*,asset::RenderAssetUsages,mesh::Indices,render::render_resource::PrimitiveTopology};
use nemesis_core::ice::Role;
use crate::{Art,sculpt,part,mat};
#[derive(Resource)]pub(super) struct IceCars{hulls:Vec<Handle<Mesh>>,cabins:Vec<Handle<Mesh>>,metal:Handle<StandardMaterial>,carbon:Handle<StandardMaterial>,accent:Handle<StandardMaterial>,glass:Handle<StandardMaterial>}
fn shell(sections:&[(f32,f32,f32,f32)],cabin:bool)->Mesh{
 let mut vertices=Vec::new();let mut normals=Vec::new();let mut uv=Vec::new();let mut indices=Vec::new();
 let rings:Vec<[Vec3;12]>=sections.iter().map(|&(z,w,lo,hi)|{let h=hi-lo;let f=if cabin{0.64}else{0.72};
 [Vec3::new(-w*0.65,lo,z),Vec3::new(w*0.65,lo,z),Vec3::new(w*0.91,lo+h*0.08,z),Vec3::new(w,lo+h*0.25,z),Vec3::new(w*0.98,lo+h*0.66,z),Vec3::new(w*0.88,lo+h*0.88,z),Vec3::new(w*f,hi,z),Vec3::new(-w*f,hi,z),Vec3::new(-w*0.88,lo+h*0.88,z),Vec3::new(-w*0.98,lo+h*0.66,z),Vec3::new(-w,lo+h*0.25,z),Vec3::new(-w*0.91,lo+h*0.08,z)]}).collect();
 let mut face=|v:&[Vec3]|{let n=(v[1]-v[0]).cross(v[2]-v[0]).normalize_or_zero();if n.length_squared()<0.1{return;}let start=vertices.len() as u32;for (j,p) in v.iter().enumerate(){vertices.push(p.to_array());normals.push(n.to_array());uv.push([(j%2)as f32,(j/2)as f32]);}for i in 1..v.len()-1{indices.extend([start,start+i as u32,start+i as u32+1]);}};
 for w in rings.windows(2){for i in 0..12{let j=(i+1)%12;face(&[w[0][i],w[0][j],w[1][j],w[1][i]]);}}
 let mut front=rings[0];front.reverse();face(&front);face(rings.last().unwrap());
 Mesh::new(PrimitiveTopology::TriangleList,RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION,vertices).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL,normals).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0,uv).with_inserted_indices(Indices::U32(indices))
}
impl IceCars{
 pub(super) fn new(meshes:&mut Assets<Mesh>,ms:&mut Assets<StandardMaterial>)->Self{
 let mut hulls=Vec::new();let mut cabins=Vec::new();
 for k in 0..5{let (w,l,roof)=[(1.12,1.,1.78),(1.02,1.05,1.48),(1.32,1.02,2.02),(1.10,0.98,1.68),(1.21,0.96,1.91)][k];
 let mut sections=[(-2.24,0.71,0.34,0.69),(-2.08,0.92,0.27,0.85),(-1.65,1.,0.26,1.01),(-1.13,1.02,0.25,1.06),(-0.54,0.94,0.25,1.10),(0.52,0.94,0.25,1.13),(1.12,1.02,0.26,1.11),(1.68,1.,0.29,1.03),(2.05,0.91,0.33,0.89),(2.19,0.72,0.39,0.77)];
 for t in &mut sections{t.0*=l;t.1*=w;}hulls.push(meshes.add(shell(&sections,false)));
 let mut glass=[(-1.13,0.70,0.99,1.04),(-0.92,0.78,1.0,1.22),(-0.54,0.79,1.04,roof-0.12),(-0.28,0.78,1.08,roof),(0.52,0.78,1.10,roof),(0.82,0.76,1.08,roof-0.13),(1.29,0.64,0.99,1.07)];
 for t in &mut glass{t.0*=l;t.1*=w;}cabins.push(meshes.add(shell(&glass,true)));}
 let metal=ms.add(StandardMaterial{base_color:Color::srgb(0.56,0.70,0.81),metallic:0.78,perceptual_roughness:0.25,..default()});
 let carbon=mat(ms,Color::srgb(0.035,0.055,0.082));
 let accent=mat(ms,Color::srgb(0.86,0.82,0.68));
 let glass=ms.add(StandardMaterial{base_color:Color::srgb(0.045,0.10,0.19),metallic:0.32,perceptual_roughness:0.14,reflectance:0.7,..default()});
 Self{hulls,cabins,metal,carbon,accent,glass}
 }
 pub(super) fn spawn(&self,cmd:&mut Commands,a:&Art,role:Role,paint:Handle<StandardMaterial>,blue:bool,player:bool)->Entity{
 let k=role as usize;let (w,l,roof)=[(1.12,1.,1.78),(1.02,1.05,1.48),(1.32,1.02,2.02),(1.10,0.98,1.68),(1.21,0.96,1.91)][k];
 let root=cmd.spawn(Transform::IDENTITY).id();
 sculpt(cmd,a,root,self.hulls[k].clone(),Vec3::ZERO,Vec3::ONE,paint.clone(),Quat::IDENTITY,false);
 sculpt(cmd,a,root,self.cabins[k].clone(),Vec3::ZERO,Vec3::ONE,self.glass.clone(),Quat::IDENTITY,false);
 let trim=if player{self.accent.clone()}else{self.metal.clone()};
 let lamp=if blue{a.plasma.clone()}else{a.ember.clone()};
 // Thin roof panel, pillars, aerodynamic splitter, rear diffuser and radiator grilles.
 sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(0.,roof+0.015,0.12*l),Vec3::new(w*1.04,0.065,0.80*l),paint.clone(),Quat::IDENTITY,false);
 for side in [-1.,1.]{
 for z in [-1.34,1.34]{let x=side*w*0.91;let z=z*l;let rot=Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
 sculpt(cmd,a,root,a.tire.clone(),Vec3::new(x,0.46,z),Vec3::new(1.10,1.26,1.10),a.rubber.clone(),rot,true);
 sculpt(cmd,a,root,a.rim.clone(),Vec3::new(x+side*0.235,0.46,z),Vec3::new(1.30,0.92,1.30),self.metal.clone(),rot,false);
 sculpt(cmd,a,root,a.rim.clone(),Vec3::new(x+side*0.28,0.46,z),Vec3::new(0.56,0.80,0.56),self.carbon.clone(),rot,false);
 for j in 0..5{let ang=j as f32*std::f32::consts::TAU/5.;sculpt(cmd,a,root,a.cube.clone(),Vec3::new(x+side*0.29,0.46+ang.cos()*0.18,z+ang.sin()*0.18),Vec3::new(0.045,0.08,0.24),self.carbon.clone(),Quat::from_rotation_x(-ang+std::f32::consts::FRAC_PI_2),false);}
 // A chamfered fender is integrated into the upper shoulder; it leaves the wheel exposed.
 sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(side*w*0.92,0.91,z),Vec3::new(0.47,0.22,0.93),paint.clone(),Quat::IDENTITY,false);
 }
 part(cmd,a,root,Vec3::new(side*w*0.99,0.46,0.),Vec3::new(0.15,0.16,1.70*l),self.carbon.clone(),false);
 part(cmd,a,root,Vec3::new(side*w*1.065,0.69,0.1),Vec3::new(0.038,0.07,1.33*l),trim.clone(),false);
 for z in [-0.52,0.47]{part(cmd,a,root,Vec3::new(side*w*0.77,roof-0.25,z*l),Vec3::new(0.055,0.34,0.10),paint.clone(),false);}
 sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(side*w*0.89,1.10,-0.75*l),Vec3::new(0.32,0.16,0.32),paint.clone(),Quat::from_rotation_y(side*0.18),false);
 sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(side*w*0.69,0.75,-2.07*l),Vec3::new(0.60,0.13,0.25),a.white.clone(),Quat::from_rotation_y(side*0.22),false);
 part(cmd,a,root,Vec3::new(side*w*0.66,0.80,2.08*l),Vec3::new(0.53,0.10,0.07),a.red.clone(),false);
 part(cmd,a,root,Vec3::new(side*w*0.69,0.62,2.20*l),Vec3::new(0.31,0.23,0.26),self.carbon.clone(),false);
 part(cmd,a,root,Vec3::new(side*w*0.69,0.62,2.34*l),Vec3::new(0.19,0.14,0.045),lamp.clone(),false);
 if matches!(role,Role::Ares|Role::Titan|Role::Phantom){part(cmd,a,root,Vec3::new(side*w*0.65,roof-0.20,1.65*l),Vec3::new(0.10,0.38,0.14),self.carbon.clone(),false);}
 }
 sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(0.,0.30,-2.05*l),Vec3::new(w*1.95,0.13,0.45),self.carbon.clone(),Quat::IDENTITY,false);
 sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(0.,0.63,-2.16*l),Vec3::new(w*0.90,0.25,0.08),self.carbon.clone(),Quat::IDENTITY,false);
 for i in 0..7{part(cmd,a,root,Vec3::new((i as f32-3.)*w*0.105,0.63,-2.21*l),Vec3::new(0.045,0.20,0.04),self.metal.clone(),false);}
 part(cmd,a,root,Vec3::new(0.,0.34,2.05*l),Vec3::new(w*1.75,0.17,0.30),self.carbon.clone(),false);
 for i in 0..5{part(cmd,a,root,Vec3::new((i as f32-2.)*0.31,0.30,2.17*l),Vec3::new(0.07,0.19,0.37),self.carbon.clone(),false);}
 if matches!(role,Role::Ares|Role::Titan|Role::Phantom){sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(0.,roof,1.68*l),Vec3::new(w*2.03,0.10,0.48),paint.clone(),Quat::from_rotation_x(-0.08),false);}
 // Class-specific silhouettes, rather than five identical cars with recolors.
 match role{Role::Titan=>{for side in [-1.,1.]{sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(side*w*0.82,0.88,-1.88*l),Vec3::new(0.55,0.34,0.47),trim.clone(),Quat::IDENTITY,false);}},Role::Nemesis=>{for side in [-1.,1.]{part(cmd,a,root,Vec3::new(side*w*0.67,1.15,1.36*l),Vec3::new(0.28,0.24,0.92),a.violet.clone(),false);}},Role::Hephaestus=>{sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(0.,1.18,1.47*l),Vec3::new(1.12,0.30,0.69),self.metal.clone(),Quat::IDENTITY,false);part(cmd,a,root,Vec3::new(0.,1.34,1.47*l),Vec3::new(0.67,0.06,0.08),a.green.clone(),false);},_=>{}}
 // Narrow racing stripes on the hood, not thick yellow blocks over the body.
 for side in [-1.,1.]{part(cmd,a,root,Vec3::new(side*0.28,1.07,-1.30*l),Vec3::new(0.11,0.03,0.72*l),trim.clone(),false);}
 root
 }
}
