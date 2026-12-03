//! Build branches are gameplay modifiers, not permanent account power.
use serde::{Serialize,Deserialize};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Branch{#[default] None,Siege,Tempo,Recovery}
impl Branch{pub fn name(self)->&'static str{match self{Self::None=>"NONE",Self::Siege=>"SIEGE",Self::Tempo=>"TEMPO",Self::Recovery=>"RECOVERY"}}}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ReleaseEvent{pub id:u64,pub root:u64,pub expires:u64,pub recovered:u32,pub rewarded:bool}
