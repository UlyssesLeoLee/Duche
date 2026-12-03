//! Shared data and balancing rules. No rendering or networking dependencies.
use serde::{Serialize,Deserialize};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Weapon{#[default] Cannon,Autocannon,Shotgun,Railgun,Arc,Missile}
impl Weapon{
 pub const ALL:[Self;6]=[Self::Cannon,Self::Autocannon,Self::Shotgun,Self::Railgun,Self::Arc,Self::Missile];
 pub fn name(self)->&'static str{match self{Self::Cannon=>"CANNON",Self::Autocannon=>"AUTOCANNON",Self::Shotgun=>"SHOTGUN",Self::Railgun=>"RAILGUN",Self::Arc=>"ARC",Self::Missile=>"MISSILE"}}
 // damage, ticks between shots, range multiplier, minimum target count
 pub fn stats(self)->(f32,f32,f32,usize){match self{Self::Cannon=>(1.,1.,1.,1),Self::Autocannon=>(0.55,0.5,0.85,1),Self::Shotgun=>(1.45,1.5,0.60,2),Self::Railgun=>(2.0,2.,1.6,1),Self::Arc=>(0.8,1.2,0.80,3),Self::Missile=>(1.6,1.8,1.25,2)}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Vehicle{#[default] Vanguard,Interceptor,Juggernaut,Artillery,Engineer}
impl Vehicle{
 pub const ALL:[Self;5]=[Self::Vanguard,Self::Interceptor,Self::Juggernaut,Self::Artillery,Self::Engineer];
 pub fn name(self)->&'static str{match self{Self::Vanguard=>"VANGUARD",Self::Interceptor=>"INTERCEPTOR",Self::Juggernaut=>"JUGGERNAUT",Self::Artillery=>"ARTILLERY",Self::Engineer=>"ENGINEER"}}
 // weapon, armor damage taken %, speed, magnet
 pub fn stats(self)->(Weapon,u32,f32,f32){match self{Self::Vanguard=>(Weapon::Cannon,100,75.,100.),Self::Interceptor=>(Weapon::Autocannon,125,94.,85.),Self::Juggernaut=>(Weapon::Shotgun,65,57.,105.),Self::Artillery=>(Weapon::Railgun,115,65.,90.),Self::Engineer=>(Weapon::Arc,90,70.,148.)}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Sector{Downtown,Construction,Interchange,Tunnel,Industrial}
impl Sector{
 pub const ALL:[Self;5]=[Self::Downtown,Self::Construction,Self::Interchange,Self::Tunnel,Self::Industrial];
 pub fn name(self)->&'static str{match self{Self::Downtown=>"DOWNTOWN",Self::Construction=>"ROADWORK",Self::Interchange=>"INTERCHANGE",Self::Tunnel=>"TUNNEL",Self::Industrial=>"INDUSTRIAL"}}
 // spawn interval in ticks, base speed multiplier, misbehavior percentage bonus, restricted lane
 pub fn rules(self)->(u64,f32,u64,Option<i32>){match self{Self::Downtown=>(14,1.,0,None),Self::Construction=>(18,0.72,8,Some(2)),Self::Interchange=>(8,1.1,10,None),Self::Tunnel=>(12,0.82,4,None),Self::Industrial=>(10,0.86,16,None)}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Gear{HeavyCaliber,Overclock,LongShot,Magnet,SplitFire,Turbo,Armor,Repair,PressureValve,FastCapacitor}
impl Gear{pub const EQUIPPABLE:[Self;9]=[Self::HeavyCaliber,Self::Overclock,Self::LongShot,Self::Magnet,Self::SplitFire,Self::Turbo,Self::Armor,Self::PressureValve,Self::FastCapacitor];pub fn short(self)->&'static str{match self{Self::HeavyCaliber=>"DMG",Self::Overclock=>"SPD",Self::LongShot=>"RNG",Self::Magnet=>"MAG",Self::SplitFire=>"SPL",Self::Turbo=>"TRB",Self::Armor=>"ARM",Self::Repair=>"RPR",Self::PressureValve=>"HRN",Self::FastCapacitor=>"CAP"}}pub fn name(self)->&'static str{match self{Self::HeavyCaliber=>"CALIBER",Self::Overclock=>"OVERCLOCK",Self::LongShot=>"SCOPE",Self::Magnet=>"MAGNET",Self::SplitFire=>"SPLITTER",Self::Turbo=>"TURBO",Self::Armor=>"ARMOR",Self::Repair=>"REPAIR",Self::PressureValve=>"HORN AMP",Self::FastCapacitor=>"CAPACITOR"}}}
