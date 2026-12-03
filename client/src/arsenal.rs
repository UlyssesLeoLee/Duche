//! Visible weapon assembly and pending projectiles, derived from authoritative state.
use bevy::prelude::*;
use nemesis_core::catalog::Weapon;
use crate::{Game,Art,Player,part,location,shape};
#[derive(Component)]pub(crate) struct Mount;
#[derive(Component)]pub(crate) struct Projectile{ id:u64,fired:u64 }
#[derive(Component)]pub(crate) struct Signal;
#[derive(Component)]pub(crate) struct SignalLamp(bool);
pub(crate) fn update(mut cmd:Commands,g:Res<Game>,a:Res<Art>,player:Query<Entity,With<Player>>,mounts:Query<Entity,With<Mount>>,mut last:Local<Option<(Weapon,bool,u32)>>,mut projectiles:Query<(Entity,&Projectile,&mut Transform),Without<Signal>>,mut signal:Query<(Entity,&mut Transform),With<Signal>>,mut lamps:Query<(&SignalLamp,&mut Visibility)>){
 let s=&g.sim;let key=(s.weapon,s.evolved,s.mastery);
 if *last!=Some(key){for e in &mounts{cmd.entity(e).despawn();}if let Ok(p)=player.single(){let root=cmd.spawn((Transform::IDENTITY,Mount)).id();cmd.entity(p).add_child(root);let color=if s.evolved{a.gold.clone()}else{a.blue.clone()};let barrels=match s.weapon{Weapon::Cannon=>1,Weapon::Autocannon=>4,Weapon::Shotgun=>2,Weapon::Railgun=>2,Weapon::Arc=>3,Weapon::Missile=>6};
 for i in 0..barrels{let x=(i as f32-(barrels-1)as f32/2.)*if barrels>3{0.27}else{0.48};let l=match s.weapon{Weapon::Railgun=>2.5,Weapon::Shotgun=>1.1,Weapon::Missile=>1.3,_=>1.65};let wide=if s.weapon==Weapon::Cannon{0.45}else{0.21};part(&mut cmd,&a,root,Vec3::new(x,2.18,-0.75),Vec3::new(wide,0.31,l),a.ink.clone(),true);part(&mut cmd,&a,root,Vec3::new(x,2.18,-0.75-l*0.48),Vec3::new(wide*1.35,0.38,0.24),color.clone(),true);}
 for x in [-0.66,0.66]{part(&mut cmd,&a,root,Vec3::new(x,2.02,0.55),Vec3::new(0.32,0.36,0.82),color.clone(),true);}*last=Some(key);}}
 let pos=|shot:&nemesis_core::combat::Pending|->Option<Vec3>{let target=s.cars.iter().find(|c|c.id==shot.id)?;let start=location(shot.source_x,shot.source_pos,s.pos)+Vec3::Y*2.18;let end=location(target.x,target.pos,s.pos)+Vec3::Y;let f=(s.tick.saturating_sub(shot.fired)as f32/(shot.due-shot.fired).max(1)as f32).clamp(0.,1.);Some(start.lerp(end,f)+Vec3::Y*(if shot.kind==8{(f*std::f32::consts::PI).sin()*1.2}else{0.}))};
 for(e,p,mut tr)in &mut projectiles{if let Some(v)=s.pending.iter().find(|q|q.id==p.id&&q.fired==p.fired).and_then(pos){tr.translation=v;}else{cmd.entity(e).despawn();}}
 for shot in &s.pending{if projectiles.iter().any(|(_,p,_)|p.id==shot.id&&p.fired==shot.fired){continue;}if let Some(p)=pos(shot){let e=shape(&mut cmd,&a,a.sphere.clone(),p,Vec3::new(0.24,0.24,0.65),if shot.kind==8{a.flare.clone()}else{a.white.clone()});cmd.entity(e).insert(Projectile{id:shot.id,fired:shot.fired});}}
 // Signal line is a real mesh linked to lawful stop coordinates.
 let z=location(1.,s.signal_line(),s.pos).z;
 if let Ok((e,mut tr))=signal.single_mut(){tr.translation.z=z;cmd.entity(e).insert(if s.stage>1{Visibility::Visible}else{Visibility::Hidden});}else{let root=cmd.spawn((Transform::from_xyz(0.,0.,z),Signal,Visibility::Hidden)).id();for lane in -1..=1{part(&mut cmd,&a,root,Vec3::new(lane as f32*5.6,0.03,0.),Vec3::new(4.9,0.04,0.18),a.white.clone(),false);}for x in [-8.3,8.3]{part(&mut cmd,&a,root,Vec3::new(x,1.9,0.),Vec3::new(0.16,3.8,0.16),a.ink.clone(),true);part(&mut cmd,&a,root,Vec3::new(x,3.6,0.),Vec3::new(0.6,0.8,0.42),a.ink.clone(),true);for red in [true,false]{let e=part(&mut cmd,&a,root,Vec3::new(x,3.6,0.25),Vec3::new(0.36,0.36,0.15),if red{a.red.clone()}else{a.green.clone()},false);cmd.entity(e).insert((SignalLamp(red),Visibility::Hidden));}}}
 for(l,mut v)in &mut lamps{*v=if l.0==s.signal_red(){Visibility::Inherited}else{Visibility::Hidden};}
}
