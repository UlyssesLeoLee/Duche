//! Distinct roadside sets, tied to the actual selected route sector.
use bevy::prelude::*;
use nemesis_core::catalog::Sector;
use crate::{Art,Game,RoadStrip,block,mat};
#[derive(Component)]pub(crate) struct CityStrip;
#[derive(Component)]pub(crate) struct Zone(Sector);
pub(crate) fn setup(cmd:&mut Commands,a:&Art,ms:&mut Assets<StandardMaterial>){
 let dark=mat(ms,Color::srgb(0.16,0.19,0.23));let concrete=mat(ms,Color::srgb(0.37,0.38,0.39));let rust=mat(ms,Color::srgb(0.56,0.19,0.10));let ochre=mat(ms,Color::srgb(0.53,0.40,0.13));let steel=mat(ms,Color::srgb(0.25,0.34,0.42));
 for sector in [Sector::Construction,Sector::Interchange,Sector::Tunnel,Sector::Industrial]{for i in 0..18{let z=20.-i as f32*11.7;for side in [-1.,1.]{
 let root=cmd.spawn((Transform::from_xyz(side*10.7,0.,z),RoadStrip(z),Zone(sector),Visibility::Hidden)).id();
 let mut put=|p:Vec3,s:Vec3,m:Handle<StandardMaterial>|{let e=block(cmd,a,p,s,m);cmd.entity(root).add_child(e);};
 put(Vec3::new(0.,0.17,0.),Vec3::new(2.2,0.28,11.5),concrete.clone());
 match sector{
 Sector::Construction=>{for k in 0..8{put(Vec3::new(-side*1.1,0.43,-5.1+k as f32*1.4),Vec3::new(0.55,0.75,1.28),if k%2==0{rust.clone()}else{concrete.clone()});}put(Vec3::new(side*4.5,0.65,0.),Vec3::new(4.0,1.2,7.8),ochre.clone());for k in 0..3{put(Vec3::new(side*4.5,1.35,-2.5+k as f32*2.4),Vec3::new(4.1,0.18,0.25),dark.clone());}if i%2==0{put(Vec3::new(side*6.7,3.2,1.),Vec3::new(0.42,6.4,0.42),ochre.clone());put(Vec3::new(side*4.5,6.4,1.),Vec3::new(4.8,0.3,0.4),ochre.clone());}},
 Sector::Interchange=>{put(Vec3::new(side*3.2,1.9,-3.8),Vec3::new(0.9,3.8,0.9),concrete.clone());put(Vec3::new(side*3.2,1.9,3.8),Vec3::new(0.9,3.8,0.9),concrete.clone());put(Vec3::new(side*5.0,3.9,0.),Vec3::new(4.1,0.8,11.5),dark.clone());put(Vec3::new(side*3.2,4.38,0.),Vec3::new(0.32,0.3,11.5),steel.clone());},
 Sector::Tunnel=>{put(Vec3::new(side*1.8,1.8,0.),Vec3::new(0.65,3.6,11.65),dark.clone());put(Vec3::new(side*1.8,3.65,0.),Vec3::new(1.1,0.25,11.65),steel.clone());for k in 0..3{put(Vec3::new(side*1.42,2.15,-4.+k as f32*4.),Vec3::new(0.08,0.32,1.4),a.white.clone());put(Vec3::new(side*1.4,0.75,-4.+k as f32*4.),Vec3::new(0.09,0.12,0.6),a.yellow.clone());}put(Vec3::new(side*5.0,0.8,0.),Vec3::new(5.5,1.6,11.6),dark.clone());},
 Sector::Industrial=>{for k in 0..2{let x=side*(4.5+k as f32*3.4);let color=if (i+k)%3==0{rust.clone()}else if (i+k)%3==1{steel.clone()}else{ochre.clone()};put(Vec3::new(x,1.0,0.),Vec3::new(2.9,2.,9.7),color.clone());for j in 0..10{put(Vec3::new(x-side*1.48,1.,-4.4+j as f32*0.95),Vec3::new(0.07,1.85,0.08),dark.clone());}put(Vec3::new(x,2.06,0.),Vec3::new(3.0,0.12,9.9),steel.clone());}},
 _=>{}
 }
 }}}
}
pub(crate) fn update(g:Res<Game>,mut zone:Query<(&Zone,&mut Visibility),Without<CityStrip>>,mut city:Query<&mut Visibility,(With<CityStrip>,Without<Zone>)>){let sector=g.sim.sector();if !g.is_changed(){return;}for(z,mut v)in &mut zone{let want=if z.0==sector{Visibility::Inherited}else{Visibility::Hidden};if *v!=want{*v=want;}}for mut v in &mut city{let want=if sector==Sector::Downtown{Visibility::Inherited}else{Visibility::Hidden};if *v!=want{*v=want;}}}
