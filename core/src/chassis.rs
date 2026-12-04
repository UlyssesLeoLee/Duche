//! Independent chassis progression: milestones, not combat scrap.
use serde::{Serialize,Deserialize};
use crate::catalog::Vehicle;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum ChassisUpgrade{Armor,Engine,Collector,Signal,Battery,Evolution,Mastery}
impl ChassisUpgrade{
 pub const MODULES:[Self;5]=[Self::Armor,Self::Engine,Self::Collector,Self::Signal,Self::Battery];
 pub fn index(self)->Option<usize>{match self{Self::Armor=>Some(0),Self::Engine=>Some(1),Self::Collector=>Some(2),Self::Signal=>Some(3),Self::Battery=>Some(4),_=>None}}
 pub fn label(self)->&'static str{match self{Self::Armor=>"CHASSIS / -8% ARMOR DMG",Self::Engine=>"ENGINE / +5 SPEED",Self::Collector=>"COLLECTOR / +22 RANGE",Self::Signal=>"HORN / +5 PRESSURE",Self::Battery=>"BATTERY / +2 ENERGY/SEC",Self::Evolution=>"LEGENDARY / VEHICLE EVOLVE",Self::Mastery=>"MYTHIC / VEHICLE MASTERY"}}
}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
pub struct Chassis{pub ranks:[u8;5],pub level:u32,pub evolved:bool,pub mastery:u8,pub distance:f32}
impl Chassis{
 pub fn rank(&self,u:ChassisUpgrade)->u8{u.index().map(|i|self.ranks[i]).unwrap_or(0)}
 pub fn can_apply(&self,u:ChassisUpgrade)->bool{match u{ChassisUpgrade::Evolution=>!self.evolved&&self.ranks.iter().map(|r|*r as u32).sum::<u32>()>=3,ChassisUpgrade::Mastery=>self.evolved&&self.mastery<2,_=>self.rank(u)<3}}
 pub fn apply(&mut self,u:ChassisUpgrade)->bool{if !self.can_apply(u){return false;}match u{ChassisUpgrade::Evolution=>self.evolved=true,ChassisUpgrade::Mastery=>self.mastery+=1,_=>self.ranks[u.index().unwrap()]+=1}self.level+=1;true}
 pub fn name(&self,v:Vehicle)->&'static str{if !self.evolved{return v.name();}match v{Vehicle::Vanguard=>"AEGIS",Vehicle::Interceptor=>"PHANTOM",Vehicle::Juggernaut=>"TITAN",Vehicle::Artillery=>"HYPERION",Vehicle::Engineer=>"HEPHAESTUS"}}
 pub fn passive(&self,v:Vehicle)->&'static str{match v{Vehicle::Vanguard=>"KILL: ENERGY",Vehicle::Interceptor=>"FAST LANE CHANGE",Vehicle::Juggernaut=>"HORN DAMAGE REDUCTION",Vehicle::Artillery=>"RAIL COOLDOWN",Vehicle::Engineer=>"FLOW: EXTRA SCRAP"}}
}
