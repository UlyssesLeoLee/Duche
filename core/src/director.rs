//! Seeded, telegraphed traffic formations, independent of combat randomness.
use serde::{Serialize,Deserialize};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Formation{#[default] Bottleneck,Column,Pack,Weave,Relief}
impl Formation{
 pub fn name(self)->&'static str{match self{Self::Bottleneck=>"BOTTLENECK",Self::Column=>"COLUMN",Self::Pack=>"PACK",Self::Weave=>"WEAVE",Self::Relief=>"RELIEF"}}
 pub fn at(seed:u64,slot:u64)->Self{match (seed.wrapping_add(slot.wrapping_mul(7))%5)as u8{0=>Self::Bottleneck,1=>Self::Column,2=>Self::Pack,3=>Self::Weave,_=>Self::Relief}}
 pub fn slots(self,lane:i32)->Vec<(i32,f32,f32)>{match self{Self::Bottleneck=>vec![(lane,235.,9.),(lane,181.,24.),(lane,127.,24.)],Self::Column=>vec![(lane,290.,18.),(lane,234.,24.),(lane,178.,28.)],Self::Pack=>vec![(0,225.,18.),(1,235.,18.),(2,245.,18.)],Self::Weave=>vec![(lane,240.,33.),((lane+1)%3,180.,30.)],Self::Relief=>vec![]}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Difficulty{Relaxed,#[default] Standard,Expert}
impl Difficulty{pub fn trip(self)->u64{30*match self{Self::Relaxed=>270,Self::Standard=>210,Self::Expert=>165}}pub fn jam(self)->f32{match self{Self::Relaxed=>60.,Self::Standard=>45.,Self::Expert=>35.}}pub fn boss_health(self)->u32{match self{Self::Relaxed=>85,Self::Standard=>100,Self::Expert=>135}}pub fn boss_open(self)->u64{match self{Self::Relaxed=>40,Self::Standard=>30,Self::Expert=>24}}pub fn boss_window_percent(self)->u32{match self{Self::Relaxed=>55,Self::Standard=>40,Self::Expert=>30}}pub fn repair(self)->u32{match self{Self::Relaxed=>20,Self::Standard=>12,Self::Expert=>6}}pub fn relief(self)->f32{match self{Self::Relaxed=>12.,Self::Standard=>8.,Self::Expert=>5.}}pub fn name(self)->&'static str{match self{Self::Relaxed=>"RELAXED",Self::Standard=>"STANDARD",Self::Expert=>"EXPERT"}}}

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Challenge{#[default] None,Express,Iron}
impl Challenge{pub fn name(self)->&'static str{match self{Self::None=>"NORMAL ROUTE",Self::Express=>"EXPRESS",Self::Iron=>"IRON RUN"}}pub fn required_wins(self)->u64{match self{Self::None=>0,Self::Express=>1,Self::Iron=>3}}pub fn bonus(self)->u64{match self{Self::None=>100,Self::Express=>125,Self::Iron=>135}}}
