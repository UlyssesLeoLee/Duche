//! Chassis modules have separate visible attachments; weapon mounts remain in arsenal.
use bevy::prelude::*;
use crate::{Art,Game,Player,part,sculpt};
use nemesis_core::catalog::Vehicle;
#[derive(Component)]pub(crate) struct ChassisMount;
pub(crate) fn update(mut cmd:Commands,g:Res<Game>,a:Res<Art>,player:Query<Entity,With<Player>>,mounts:Query<Entity,With<ChassisMount>>,mut prior:Local<Option<(Vehicle,[u8;5],bool,u8)>>){
 let s=&g.sim;let key=(s.vehicle,s.chassis.ranks,s.chassis.evolved,s.chassis.mastery);if *prior==Some(key){return;}let Ok(player)=player.single()else{return;};*prior=Some(key);for e in &mounts{cmd.entity(e).despawn();}
 let root=cmd.spawn((ChassisMount,Transform::IDENTITY)).id();cmd.entity(player).add_child(root);
 let [armor,engine,collector,signal,battery]=s.chassis.ranks;let hue=if s.chassis.evolved{match s.vehicle{Vehicle::Vanguard=>a.gold.clone(),Vehicle::Interceptor=>a.plasma.clone(),Vehicle::Juggernaut=>a.ember.clone(),Vehicle::Artillery=>a.violet.clone(),Vehicle::Engineer=>a.green.clone()}}else{a.ink.clone()};
 for side in [-1.,1.]{
 for i in 0..armor{let z=-1.25+i as f32*0.78;sculpt(&mut cmd,&a,root,a.chassis.clone(),Vec3::new(side*1.19,0.83,z),Vec3::new(0.26,0.45,0.70),hue.clone(),Quat::IDENTITY,true);}
 for i in 0..engine{let x=side*(0.49+i as f32*0.25);part(&mut cmd,&a,root,Vec3::new(x,0.63,2.25),Vec3::new(0.19,0.22,0.65),a.ink.clone(),true);part(&mut cmd,&a,root,Vec3::new(x,0.63,2.58),Vec3::new(0.14,0.15,0.09),a.plasma.clone(),false);}
 if collector>0{part(&mut cmd,&a,root,Vec3::new(side*1.30,0.44,1.55),Vec3::new(0.24,0.23,0.48+collector as f32*0.13),a.green.clone(),true);}
 if signal>0{part(&mut cmd,&a,root,Vec3::new(side*0.76,1.42,-1.0),Vec3::new(0.20,0.25,0.30+signal as f32*0.10),a.gold.clone(),true);}
 for i in 0..battery{part(&mut cmd,&a,root,Vec3::new(side*0.91,1.05,0.20+i as f32*0.39),Vec3::new(0.16,0.17,0.30),a.plasma.clone(),true);}
 if s.chassis.evolved{
 let (x,y,z,dim)=match s.vehicle{Vehicle::Vanguard=>(1.14,0.87,-1.48,Vec3::new(0.42,0.55,0.74)),Vehicle::Interceptor=>(0.95,1.35,1.70,Vec3::new(0.36,0.16,0.94)),Vehicle::Juggernaut=>(1.20,1.00,-0.45,Vec3::new(0.48,0.78,1.82)),Vehicle::Artillery=>(0.92,1.35,0.95,Vec3::new(0.27,0.40,1.24)),Vehicle::Engineer=>(1.25,0.58,0.95,Vec3::new(0.35,0.30,1.28))};
 sculpt(&mut cmd,&a,root,a.chassis.clone(),Vec3::new(side*x,y,z),dim,hue.clone(),Quat::IDENTITY,true);
 for i in 0..s.chassis.mastery{part(&mut cmd,&a,root,Vec3::new(side*0.82,1.55,0.78+i as f32*0.25),Vec3::new(0.17,0.12,0.20),a.gold.clone(),false);}
 }
 }
}
