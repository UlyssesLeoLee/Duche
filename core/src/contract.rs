//! Optional sector challenges. Never require harming lawful cars or prevent progress.
use serde::{Serialize,Deserialize};
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Contract{Flow,Precision,Salvage,Efficiency,Combo}
impl Contract{
 pub fn at(seed:u64,stage:u32)->Self{match (seed.wrapping_add(stage as u64)%5)as u8{0=>Self::Flow,1=>Self::Precision,2=>Self::Salvage,3=>Self::Efficiency,_=>Self::Combo}}
 pub fn name(self)->&'static str{match self{Self::Flow=>"RESTORE FLOW",Self::Precision=>"LAST-SECOND HITS",Self::Salvage=>"RECOVER SCRAP",Self::Efficiency=>"KEEP MOVING",Self::Combo=>"BUILD COMBO"}}
 pub fn target(self)->u32{match self{Self::Flow=>3,Self::Precision=>2,Self::Salvage=>5,Self::Efficiency=>650,Self::Combo=>4}}
}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
pub struct ContractProgress{pub precision:u32,pub salvage:u32,pub combo:u32,pub wait:f32,pub completed:u32,pub rewarded:bool}
