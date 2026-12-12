use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::ops::{Add, AddAssign, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub fn new(x:f32,y:f32)->Self { Self{x,y} }
    pub fn length(self)->f32 { (self.x*self.x+self.y*self.y).sqrt() }
    pub fn normalized(self)->Self { let n=self.length(); if n<=f32::EPSILON {Self::ZERO} else {Self::new(self.x/n,self.y/n)} }
    pub fn distance(self,r:Self)->f32 { (self-r).length() }
    pub fn from_angle(a:f32)->Self { Self::new(a.cos(),a.sin()) }
}
impl Add for Vec2 { type Output=Self; fn add(self,r:Self)->Self {Self::new(self.x+r.x,self.y+r.y)} }
impl AddAssign for Vec2 { fn add_assign(&mut self,r:Self){self.x+=r.x;self.y+=r.y;} }
impl Sub for Vec2 { type Output=Self; fn sub(self,r:Self)->Self {Self::new(self.x-r.x,self.y-r.y)} }
impl Mul<f32> for Vec2 { type Output=Self; fn mul(self,s:f32)->Self {Self::new(self.x*s,self.y*s)} }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatternKind { Radial, Fan, Spiral, Homing, Beam }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PatternSpec { pub kind:PatternKind, pub count:u16, pub speed:f32, pub damage:u16, pub spread_radians:f32, pub turn_rate:f32, pub lifetime:f32, pub radius:f32 }
impl PatternSpec {
 pub fn radial(count:u16,speed:f32,damage:u16)->Self {Self{kind:PatternKind::Radial,count:count.max(1),speed,damage,spread_radians:std::f32::consts::TAU,turn_rate:0.0,lifetime:3.0,radius:0.22}}
 pub fn fan(count:u16,speed:f32,damage:u16,spread_radians:f32)->Self {Self{kind:PatternKind::Fan,count:count.max(1),speed,damage,spread_radians:spread_radians.clamp(0.05,std::f32::consts::PI),turn_rate:0.0,lifetime:3.0,radius:0.24}}
 pub fn spiral(count:u16,speed:f32,damage:u16)->Self {Self{kind:PatternKind::Spiral,count:count.max(1),speed,damage,spread_radians:0.42,turn_rate:0.0,lifetime:4.0,radius:0.20}}
 pub fn homing(speed:f32,damage:u16,turn_rate:f32)->Self {Self{kind:PatternKind::Homing,count:1,speed,damage,spread_radians:0.0,turn_rate:turn_rate.max(0.0),lifetime:4.0,radius:0.28}}
 pub fn beam(damage:u16,lifetime:f32)->Self {Self{kind:PatternKind::Beam,count:1,speed:0.0,damage,spread_radians:0.0,turn_rate:0.0,lifetime:lifetime.max(0.05),radius:0.5}}
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Projectile { pub id:u64,pub owner:u64,pub position:Vec2,pub velocity:Vec2,pub damage:u16,pub radius:f32,pub remaining:f32,pub turn_rate:f32,pub kind:PatternKind,pub angle:f32,pub angular_velocity:f32 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Telegraph { pub id:u64,pub owner:u64,pub origin:Vec2,pub direction:Vec2,pub kind:PatternKind,pub width:f32,pub length:f32,pub remaining:f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitResult { Hit(u16), NearMiss }
#[derive(Clone, Debug, Default)]
pub struct ProjectileWorld { pub projectiles:Vec<Projectile>,pub telegraphs:Vec<Telegraph>,next_id:u64,near_miss_awards:HashSet<(u64,u64)> }
impl ProjectileWorld {
 fn alloc_id(&mut self)->u64 {self.next_id+=1;self.next_id}
 pub fn spawn_pattern(&mut self,owner:u64,origin:Vec2,aim:Vec2,spec:PatternSpec)->Vec<u64> {
  let base=aim.normalized();let base_angle=base.y.atan2(base.x);let count=spec.count.max(1) as usize;let mut ids=Vec::with_capacity(count);
  if spec.kind==PatternKind::Beam {let id=self.alloc_id();self.telegraphs.push(Telegraph{id,owner,origin,direction:base,kind:PatternKind::Beam,width:spec.radius*2.0,length:spec.lifetime,remaining:0.35});ids.push(id);return ids;}
  for i in 0..count {
   let offset=match spec.kind {PatternKind::Radial=>std::f32::consts::TAU*i as f32/count as f32,PatternKind::Fan=>if count==1{0.0}else{-spec.spread_radians*0.5+spec.spread_radians*i as f32/(count-1) as f32},PatternKind::Spiral=>spec.spread_radians*i as f32,PatternKind::Homing|PatternKind::Beam=>0.0};
   let angle=base_angle+offset;let id=self.alloc_id();
   self.projectiles.push(Projectile{id,owner,position:origin,velocity:Vec2::from_angle(angle)*spec.speed,damage:spec.damage,radius:spec.radius,remaining:spec.lifetime,turn_rate:spec.turn_rate,kind:spec.kind,angle,angular_velocity:if spec.kind==PatternKind::Spiral{1.8}else{0.0}});
   ids.push(id);
  } ids
 }
 pub fn step(&mut self,dt:f32,targets:&[(u64,Vec2)]) {
  let dt=dt.clamp(0.0,0.1);
  for p in &mut self.projectiles {
   if p.kind==PatternKind::Homing {
    if let Some((_,target))=targets.iter().filter(|(id,_)|*id!=p.owner).min_by(|a,b|p.position.distance(a.1).total_cmp(&p.position.distance(b.1))) {
     let desired=(*target-p.position).normalized();let current=p.velocity.normalized();let cross=current.x*desired.y-current.y*desired.x;let dot=(current.x*desired.x+current.y*desired.y).clamp(-1.0,1.0);let delta=cross.atan2(dot).clamp(-p.turn_rate*dt,p.turn_rate*dt);
     let rotated=Vec2::new(current.x*delta.cos()-current.y*delta.sin(),current.x*delta.sin()+current.y*delta.cos());p.velocity=rotated*p.velocity.length();
    }
   }
   if p.angular_velocity!=0.0 {p.angle+=p.angular_velocity*dt;let speed=p.velocity.length();p.velocity=Vec2::from_angle(p.angle)*speed;}
   p.position+=p.velocity*dt;p.remaining-=dt;
  }
  self.projectiles.retain(|p|p.remaining>0.0);let live:HashSet<u64>=self.projectiles.iter().map(|p|p.id).collect();self.near_miss_awards.retain(|(id,_)|live.contains(id));for t in &mut self.telegraphs{t.remaining-=dt;}self.telegraphs.retain(|t|t.remaining>0.0);
 }
 pub fn collide_circle(&mut self,target_id:u64,position:Vec2,target_radius:f32)->Vec<(u64,HitResult)> {
  let mut out=Vec::new();let mut consumed=Vec::new();let mut near_misses=Vec::new();
  for p in &self.projectiles {if p.owner==target_id{continue;}let d=p.position.distance(position);let r=p.radius+target_radius;if d<=r{out.push((p.id,HitResult::Hit(p.damage)));consumed.push(p.id);}else if d<=r+0.18&&!self.near_miss_awards.contains(&(p.id,target_id)){out.push((p.id,HitResult::NearMiss));near_misses.push((p.id,target_id));}}
  self.near_miss_awards.extend(near_misses);self.projectiles.retain(|p|!consumed.contains(&p.id));self.near_miss_awards.retain(|(id,_)|!consumed.contains(id));out
 }
 pub fn clear_owner(&mut self,owner:u64){let removed:HashSet<u64>=self.projectiles.iter().filter(|p|p.owner==owner).map(|p|p.id).collect();self.projectiles.retain(|p|p.owner!=owner);self.near_miss_awards.retain(|(id,_)|!removed.contains(id));self.telegraphs.retain(|t|t.owner!=owner);}
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn radial_pattern_evenly_distributed(){let mut w=ProjectileWorld::default();let ids=w.spawn_pattern(1,Vec2::ZERO,Vec2::new(1.0,0.0),PatternSpec::radial(8,10.0,12));assert_eq!(ids.len(),8);let mut a:Vec<f32>=w.projectiles.iter().map(|p|p.velocity.y.atan2(p.velocity.x)).collect();a.sort_by(f32::total_cmp);let gaps:Vec<f32>=(0..a.len()).map(|i|{let x=a[i];let y=if i+1<a.len(){a[i+1]}else{a[0]+std::f32::consts::TAU};y-x}).collect();assert!(gaps.iter().all(|g|(g-std::f32::consts::TAU/8.0).abs()<0.001));}
 #[test] fn fan_arc_is_bounded(){let mut w=ProjectileWorld::default();w.spawn_pattern(1,Vec2::ZERO,Vec2::new(1.0,0.0),PatternSpec::fan(5,8.0,10,1.0));assert_eq!(w.projectiles.len(),5);assert!((w.projectiles.first().unwrap().angle+0.5).abs()<0.001);assert!((w.projectiles.last().unwrap().angle-0.5).abs()<0.001);}
 #[test] fn homing_turn_rate_is_bounded(){let mut w=ProjectileWorld::default();w.spawn_pattern(1,Vec2::ZERO,Vec2::new(1.0,0.0),PatternSpec::homing(10.0,20,0.5));let before=w.projectiles[0].velocity;w.step(0.1,&[(2,Vec2::new(0.0,100.0))]);let after=w.projectiles[0].velocity;let a=before.y.atan2(before.x);let b=after.y.atan2(after.x);assert!((b-a).abs()<=0.051);}
 #[test] fn hit_consumes_projectile(){let mut w=ProjectileWorld::default();w.spawn_pattern(1,Vec2::ZERO,Vec2::new(1.0,0.0),PatternSpec::fan(1,0.0,30,0.5));let r=w.collide_circle(2,Vec2::new(0.3,0.0),0.1);assert_eq!(r,vec![(1,HitResult::Hit(30))]);assert!(w.projectiles.is_empty());}
 #[test] fn beam_emits_telegraph_first(){let mut w=ProjectileWorld::default();w.spawn_pattern(1,Vec2::ZERO,Vec2::new(1.0,0.0),PatternSpec::beam(50,1.2));assert_eq!(w.telegraphs.len(),1);assert_eq!(w.telegraphs[0].kind,PatternKind::Beam);}

 #[test] fn near_miss_is_non_damaging_and_awarded_once_per_projectile_target(){let mut w=ProjectileWorld::default();w.spawn_pattern(1,Vec2::ZERO,Vec2::new(1.0,0.0),PatternSpec::fan(1,0.0,30,0.5));let first=w.collide_circle(2,Vec2::new(0.45,0.0),0.1);assert_eq!(first,vec![(1,HitResult::NearMiss)]);let second=w.collide_circle(2,Vec2::new(0.45,0.0),0.1);assert!(second.is_empty());assert_eq!(w.projectiles.len(),1);}
}
