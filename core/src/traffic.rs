//! Deterministic traffic demand and lawful signal stops.
use serde::{Serialize,Deserialize};
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Pattern{Rush,Merge,Signal,Relief}
impl Pattern{pub fn name(self)->&'static str{match self{Self::Rush=>"RUSH",Self::Merge=>"MERGE",Self::Signal=>"SIGNAL",Self::Relief=>"RELIEF"}}}
pub fn pattern(tick:u64,stage:u32)->Pattern{match ((tick/240+stage as u64-1)%4)as u8{0=>Pattern::Rush,1=>Pattern::Merge,2=>Pattern::Signal,_=>Pattern::Relief}}
pub fn hot_lane(tick:u64,stage:u32)->i32{((tick/240+stage as u64)%3)as i32}
pub fn red_signal(tick:u64,stage:u32)->bool{stage!=1&&(tick+stage as u64*23)%240<75}
pub fn signal_gap(pos:f32,line:f32,red:bool)->f32{if red&&pos<line{(line-pos-0.5).max(0.)}else{f32::INFINITY}}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
pub struct Flow{pub breakers:u32,pub score:u64,pub combo:u32,pub best_combo:u32,pub combo_until:u64,pub released:u32,pub wave_released:u32,pub horn_kills:u32,pub bosses:u32,pub criticals:u32,pub salvage:u32,pub evolutions:u32,pub intervention_until:[u64;3],pub last_event:String}
impl Flow{
 pub fn expire(&mut self,t:u64){if t>=self.combo_until{self.combo=0;}}
 pub fn kill(&mut self,t:u64,rank:u8,horn:bool,precision:bool){self.expire(t);self.combo+=1;self.best_combo=self.best_combo.max(self.combo);self.combo_until=t+120;self.horn_kills+=horn as u32;self.bosses+=(rank==2)as u32;let base=match rank{2=>800,1=>250,_=>100};self.score+=((base+if horn{25}else{0}+if precision{50}else{0})*(100+15*self.combo.min(10))/100)as u64;self.last_event=if self.combo>=2{format!("{}x COMBO!",self.combo)}else if precision{"LAST SECOND!".into()}else{"VALID HIT".into()};}
 pub fn release(&mut self){self.released+=1;self.wave_released+=1;self.score+=75;self.last_event="TRAFFIC RELEASED +75".into();}
 pub fn grade(&self,won:bool)->&'static str{if !won{"RETRY"}else if self.score>=8000&&self.best_combo>=4{"S"}else if self.score>=5000{"A"}else if self.score>=3000{"B"}else{"C"}}
 pub fn medal_count(&self,won:bool)->u32{(self.best_combo>=3)as u32+(self.released>=6)as u32+(self.horn_kills>=5)as u32+(self.bosses>=2)as u32+(self.evolutions>0)as u32+won as u32}
}
#[cfg(test)]mod tests{use super::*;#[test]fn combo_and_lawful_signal(){let mut f=Flow::default();f.kill(1,0,false,false);f.kill(2,0,true,true);assert_eq!(f.best_combo,2);f.expire(122);assert_eq!(f.combo,0);assert_eq!(signal_gap(99.5,100.,true),0.);assert!(signal_gap(101.,100.,true).is_infinite());}}
