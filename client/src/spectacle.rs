//! Distinct, bounded 3D attack effects. Every effect is driven by a confirmed Hit.
use bevy::prelude::*;
use crate::{Art,Flash,block,shape};
use nemesis_core::Hit;
#[derive(Component)]pub(crate) struct Debris;
fn line(cmd:&mut Commands,a:&Art,src:Vec3,dst:Vec3,w:f32,mat:Handle<StandardMaterial>,life:f32){let v=dst-src;if v.length_squared()<0.0001{return;}let e=block(cmd,a,(src+dst)*0.5,Vec3::new(w,w,v.length()),mat);cmd.entity(e).insert((Transform::from_translation((src+dst)*0.5).with_rotation(Quat::from_rotation_arc(Vec3::Z,v.normalize())).with_scale(Vec3::new(w,w,v.length())),Flash{life,v:Vec3::ZERO,expand:0.}));}
fn sphere(cmd:&mut Commands,a:&Art,p:Vec3,sz:f32,mat:Handle<StandardMaterial>,life:f32,v:Vec3,expand:f32){let e=shape(cmd,a,a.sphere.clone(),p,Vec3::splat(sz),mat);cmd.entity(e).insert(Flash{life,v,expand});}
pub(crate) fn hit(cmd:&mut Commands,a:&Art,src:Vec3,dst:Vec3,h:&Hit){
 let vector=dst-src;let v=vector.normalize_or_zero();let side=Vec3::Y.cross(v).normalize_or_zero();let scale=if h.critical{1.3}else{1.};
 match h.kind{
  7=>{let mut last=src;for j in 1..=9{let f=j as f32/9.;let p=src.lerp(dst,f)+side*(f*std::f32::consts::PI).sin()*if j%2==0{0.42}else{-0.42};line(cmd,a,last,p,0.15*scale,a.plasma.clone(),0.23);line(cmd,a,last,p,0.05*scale,a.white.clone(),0.14);last=p;}},
  2|6=>{line(cmd,a,src,dst,0.23*scale,a.plasma.clone(),0.24);line(cmd,a,src,dst,0.065*scale,a.white.clone(),0.15);for sign in [-1.,1.]{line(cmd,a,src+side*sign*0.23,dst+side*sign*0.08,0.035,a.plasma.clone(),0.20);}},
  3=>{line(cmd,a,src,dst,0.32*scale,a.violet.clone(),0.24);line(cmd,a,src,dst,0.10,a.white.clone(),0.16);for j in 0..5{let f=j as f32/5.;sphere(cmd,a,src.lerp(dst,f),0.34,a.violet.clone(),0.20,Vec3::ZERO,0.8);}},
  1|5=>{for j in -2..=2{let k=j as f32;let p=dst+side*k*0.22+Vec3::Y*(k.abs()*0.08);line(cmd,a,src+side*k*0.075,p,0.055*scale,a.flare.clone(),0.12);}},
  4=>{line(cmd,a,src,src.lerp(dst,0.22),0.12,a.ember.clone(),0.12);line(cmd,a,src.lerp(dst,0.62),dst,0.05*scale,a.white.clone(),0.10);},
  8=>{sphere(cmd,a,dst,0.90*scale,a.ember.clone(),0.25,Vec3::Y*0.5,1.2);},
  _=>{line(cmd,a,src,src.lerp(dst,0.27),0.15*scale,a.flare.clone(),0.13);line(cmd,a,src.lerp(dst,0.48),dst,0.08*scale,a.white.clone(),0.12);}
 }
 sphere(cmd,a,src,0.43*scale,a.flare.clone(),0.09,Vec3::ZERO,2.);
 let hue=if matches!(h.kind,2|6|7){a.plasma.clone()}else if h.kind==3{a.violet.clone()}else{a.flare.clone()};
 let n=if h.killed{22}else{5};for i in 0..n{let angle=i as f32*2.39996;let dir=Vec3::new(angle.cos(),0.4+(i%4)as f32*0.23,angle.sin());let e=block(cmd,a,dst+dir*0.18,Vec3::new(0.10,0.10,0.44+(i%3)as f32*0.12),if i%5==0{a.ink.clone()}else{hue.clone()});cmd.entity(e).insert((Transform::from_translation(dst+dir*0.18).with_rotation(Quat::from_rotation_arc(Vec3::Z,dir.normalize())).with_scale(Vec3::new(0.10,0.10,0.48)),Flash{life:0.25+(i%5)as f32*0.055,v:dir*if h.killed{7.5}else{3.},expand:0.},Debris));}
 if h.killed{sphere(cmd,a,dst,1.4*scale,a.ember.clone(),0.18,Vec3::Y*0.3,2.);sphere(cmd,a,dst+Vec3::Y*0.3,0.75,a.flare.clone(),0.14,Vec3::Y,1.);
 for i in 0..7{let angle=i as f32*2.39996;let p=dst+Vec3::new(angle.cos()*0.75,0.4+(i%3)as f32*0.23,angle.sin()*0.75);sphere(cmd,a,p,0.58+(i%4)as f32*0.18,a.smoke.clone(),0.65,Vec3::new(angle.cos()*0.5,1.25,angle.sin()*0.5),1.4);}
 for (i,color) in [a.ember.clone(),hue,a.white.clone()].into_iter().enumerate(){cmd.spawn((Mesh3d(a.ring.clone()),MeshMaterial3d(color),Transform::from_translation(dst-Vec3::Y*0.6).with_scale(Vec3::new(0.8+i as f32*0.55,0.065,0.8+i as f32*0.55)),Flash{life:0.33+i as f32*0.1,v:Vec3::ZERO,expand:5.5+i as f32}));}
 cmd.spawn((PointLight{intensity:110000.,range:12.,color:Color::srgb(1.,0.3,0.08),..default()},Transform::from_translation(dst+Vec3::Y),Flash{life:0.12,v:Vec3::ZERO,expand:0.}));
 }
}
