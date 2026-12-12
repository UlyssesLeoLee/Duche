//! ICE BREAKOUT: authoritative fixed-step surface dynamics, separate from road mode.
use serde::{Serialize,Deserialize};
#[path="ice_deck.rs"]pub mod deck;
use std::ops::{Add,Sub,Mul};
pub const DT:f32=1./60.;
pub const R:f32=34.;
pub const H:f32=22.;
pub const SAFE:f32=R+2.4;
pub const LIMIT:f32=R+12.;
pub const MATCH_LIMIT:u32=60*480;
#[derive(Clone,Copy,Debug,Default,PartialEq,Serialize,Deserialize)]
pub struct V{pub x:f32,pub z:f32}
impl V{pub fn new(x:f32,z:f32)->Self{Self{x,z}}pub fn dot(self,b:Self)->f32{self.x*b.x+self.z*b.z}pub fn len(self)->f32{self.dot(self).sqrt()}pub fn unit(self)->Self{let l=self.len();if l>0.0001{self*(1./l)}else{Self::default()}}pub fn cap(self,m:f32)->Self{if self.len()>m{self.unit()*m}else{self}}}
impl Add for V{type Output=Self;fn add(self,b:Self)->Self{Self::new(self.x+b.x,self.z+b.z)}}impl Sub for V{type Output=Self;fn sub(self,b:Self)->Self{Self::new(self.x-b.x,self.z-b.z)}}impl Mul<f32> for V{type Output=Self;fn mul(self,b:f32)->Self{Self::new(self.x*b,self.z*b)}}
pub fn height(p:V)->f32{H*(p.len()/R).min(1.).powi(4)}
pub fn gradient(p:V)->V{let r=p.len();if r>=R{V::default()}else{p.unit()*(4.*H/R*(r/R).powi(3))}}
// Induced surface metric: horizontal velocity plus its vertical component.
pub fn surface_speed(p:V,v:V)->f32{(v.dot(v)+gradient(p).dot(v).powi(2)).sqrt()}
fn tangent_impulse(p:V,d:V,magnitude:f32)->V{let d=d.unit();d*(magnitude/(1.+gradient(p).dot(d).powi(2)).sqrt())}
fn curvature(p:V,v:V)->f32{if p.len()>=R{0.}else{4.*H/R.powi(4)*(p.dot(p)*v.dot(v)+2.*p.dot(v).powi(2))}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]pub enum Role{Ares,Phantom,Titan,Nemesis,Hephaestus}
impl Role{pub const ALL:[Self;5]=[Self::Ares,Self::Phantom,Self::Titan,Self::Nemesis,Self::Hephaestus];pub fn name(self)->&'static str{match self{Self::Ares=>"ARES",Self::Phantom=>"PHANTOM",Self::Titan=>"TITAN",Self::Nemesis=>"NEMESIS",Self::Hephaestus=>"HEPHAESTUS"}}pub fn identity(self)->&'static str{match self{Self::Ares=>"INTERCEPTOR",Self::Phantom=>"DRIFT RUNNER",Self::Titan=>"HEAVY GUARD",Self::Nemesis=>"DISRUPTOR",Self::Hephaestus=>"RESCUE ENGINEER"}}fn stats(self)->(f32,f32,f32){match self{Self::Ares=>(1.2,5.8,21.),Self::Phantom=>(0.8,6.3,23.),Self::Titan=>(1.75,5.6,20.),Self::Nemesis=>(1.05,5.9,21.),Self::Hephaestus=>(1.15,5.8,21.)}}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]pub enum Weapon{#[default] Stock,Bumper,Pulse,Hook}
impl Weapon{pub fn name(self)->&'static str{match self{Self::Stock=>"STOCK",Self::Bumper=>"IMPACT BUMPER",Self::Pulse=>"REPULSOR",Self::Hook=>"LONG MAGNET"}}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]pub enum Armor{#[default] Stock,Composite,Anchor,Reactive}
impl Armor{pub fn name(self)->&'static str{match self{Self::Stock=>"STOCK",Self::Composite=>"COMPOSITE",Self::Anchor=>"ANCHOR",Self::Reactive=>"REACTIVE"}}fn damage(self)->f32{match self{Self::Composite=>0.72,Self::Reactive=>0.86,_=>1.}}fn mass(self)->f32{if self==Self::Anchor{1.22}else{1.}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]pub enum Upgrade{Engine,Grip,Mass,Battery,Boost,Ram,Shield,Tow,Bumper,Pulse,Hook,Composite,Anchor,Reactive,EquipCannon,EquipRescue,EquipRelay,EquipScatter,EquipRepeater,EquipFlak,EquipRocket,EquipRail,EquipMortar,EquipHarpoon,EquipMagnet,EquipMine,EquipEmp,EquipDrone,EquipRepair,EquipPulseRing,EquipSpiral,EquipSeekerSwarm}
impl Upgrade{
 pub const ALL:[Self;8]=[Self::Engine,Self::Grip,Self::Mass,Self::Battery,Self::Boost,Self::Ram,Self::Shield,Self::Tow];
 pub fn name(self)->&'static str{match self{Self::Engine=>"TURBO ENGINE",Self::Grip=>"ICE GRIP",Self::Mass=>"REINFORCED FRAME",Self::Battery=>"NITRO BATTERY",Self::Boost=>"BOOST CORE",Self::Ram=>"IMPACT CORE",Self::Shield=>"ICE SHIELD",Self::Tow=>"RESCUE MAGNET",Self::Bumper=>"IMPACT BUMPER",Self::Pulse=>"REPULSOR",Self::Hook=>"LONG MAGNET",Self::Composite=>"COMPOSITE ARMOR",Self::Anchor=>"ANCHOR FRAME",Self::Reactive=>"REACTIVE ARMOR",Self::EquipCannon=>"SECOND CANNON",Self::EquipRescue=>"RESCUE ARRAY",Self::EquipRelay=>"EXTRA RELAY",Self::EquipScatter=>"SCATTERGUN",Self::EquipRepeater=>"REPEATER",Self::EquipFlak=>"FLAK BURST",Self::EquipRocket=>"SEEKER ROCKET",Self::EquipRail=>"RAIL LANCE",Self::EquipMortar=>"MORTAR",Self::EquipHarpoon=>"HARPOON",Self::EquipMagnet=>"MAGNET / MARK TARGET",Self::EquipMine=>"MINE LAYER",Self::EquipEmp=>"EMP PULSE",Self::EquipDrone=>"HUNTER DRONE",Self::EquipRepair=>"REPAIR BEAM",Self::EquipPulseRing=>"PULSE RING",Self::EquipSpiral=>"SPIRAL SUPPRESSOR",Self::EquipSeekerSwarm=>"SEEKER SWARM"}}
 pub fn detail(self)->&'static str{match self{Self::Engine=>"+12% drive power",Self::Grip=>"+0.095 ice traction",Self::Mass=>"+15% mass",Self::Battery=>"+10 energy capacity",Self::Boost=>"+1.5 m/s impulse",Self::Ram=>"+10% auto weapon impulse",Self::Shield=>"+0.4s shield",Self::Tow=>"+2m tow reach",Self::Bumper=>"AUTO SCATTER / close impulse",Self::Pulse=>"AUTO REPULSOR / close control",Self::Hook=>"AUTO MAGNET / TOW +5m",Self::Composite=>"-28% enemy damage",Self::Anchor=>"+22% mass",Self::Reactive=>"-14% damage; shield +0.5s",Self::EquipCannon=>"5–24m / balanced ballistic",Self::EquipRescue=>"0–18m / rescue beam",Self::EquipRelay=>"Adjacent range / cooldown",Self::EquipScatter=>"0.8–9m / five-pellet burst",Self::EquipRepeater=>"4–26m / rapid sustained fire",Self::EquipFlak=>"8–25m / 3.2m blast",Self::EquipRocket=>"12–34m / guided explosive",Self::EquipRail=>"14–38m / charged piercing shot",Self::EquipMortar=>"18–44m / delayed area denial",Self::EquipHarpoon=>"6–22m / pull to shooter",Self::EquipMagnet=>"7–22m / pull + next-slot mark",Self::EquipMine=>"0–14m / armed proximity trap",Self::EquipEmp=>"5–20m / energy disruption",Self::EquipDrone=>"10–30m / guided hunter",Self::EquipRepair=>"0–18m / ally repair beam",Self::EquipPulseRing=>"12 radial shots / 36m / wide dodge gaps",Self::EquipSpiral=>"2 curving shots / 38m / bounded sweep",Self::EquipSeekerSwarm=>"3 guided missiles / 50m / finite tracking"}}
 pub fn index(self)->usize{self as usize}
}
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize)]pub struct Input{pub drive:V,pub boost:bool,pub ram:bool,pub shield:bool,pub tow:bool,pub tow_enemy:bool,pub repair:bool,pub nitro:bool,#[serde(default)]pub target:Option<usize>,#[serde(default)]pub ping:bool,#[serde(default)]pub extra:[bool;4],#[serde(default)]pub aim:Option<V>,#[serde(default)]pub swap:Option<[usize;2]>,#[serde(default)]pub forge:Option<usize>,#[serde(default)]pub fuse:Option<usize>,pub choice:Option<usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Racer{pub role:Role,pub team:usize,#[serde(default)]pub jam_ticks:u32,#[serde(default)]pub seat_id:u8,pub p:V,pub v:V,pub heading:V,pub hp:f32,pub energy:f32,pub ranks:[u8;8],pub choices:Vec<Upgrade>,pub upgrades:u32,pub xp:u32,pub cd:[u32;4],pub shield:u32,pub stun:u32,pub returns:u32,pub assists:u32,pub outside:bool,pub last_escape:u32,pub last_hit:u32,#[serde(default)]pub weapon:Weapon,#[serde(default)]pub armor:Armor,#[serde(default)]pub repair:u8,#[serde(default)]pub nitro:u8,#[serde(default)]pub item_cd:u32,#[serde(default)]pub ram_window:u32,#[serde(default)]pub ally_touch:Option<(usize,u32)>,#[serde(default)]pub enemy_touch:Option<(usize,u32)>,#[serde(default)]pub pushes_out:u32,#[serde(default)]pub knocks_in:u32,#[serde(default)]pub ping_until:u32,#[serde(default)]pub supplies:[u8;4],#[serde(default)]pub grip_ticks:u32,#[serde(default)]pub smoke_ticks:u32,#[serde(default)]pub drafting:bool,#[serde(default)]pub draft_ticks:u32,#[serde(default)]pub drift_charge:f32,#[serde(default)]pub perfect_drifts:u32,#[serde(default)]pub perfect_drift_until:u32,#[serde(default)]pub deck:deck::Deck}
impl Racer{fn new(role:Role,team:usize,p:V,seat_id:u8)->Self{Self{role,team,jam_ticks:0,seat_id,p,v:V::default(),heading:p.unit(),hp:100.,energy:48.,ranks:[0;8],choices:vec![],upgrades:0,xp:0,cd:[0;4],shield:0,stun:0,returns:0,assists:0,outside:false,last_escape:0,last_hit:0,weapon:Weapon::Stock,armor:Armor::Stock,repair:1,nitro:1,item_cd:0,ram_window:0,ally_touch:None,enemy_touch:None,pushes_out:0,knocks_in:0,ping_until:0,supplies:[1;4],grip_ticks:0,smoke_ticks:0,drafting:false,draft_ticks:0,drift_charge:0.,perfect_drifts:0,perfect_drift_until:0,deck:deck::Deck::default()}}pub fn capacity(&self)->f32{100.+10.*self.ranks[3]as f32}pub fn mass(&self)->f32{self.role.stats().0*(1.+0.15*self.ranks[2]as f32)*self.armor.mass()}pub fn car_level(&self)->u32{1+self.ranks[..4].iter().map(|x|*x as u32).sum::<u32>()}pub fn skill_level(&self)->u32{1+self.ranks[4..].iter().map(|x|*x as u32).sum::<u32>()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]pub enum Result{Blue,Red,Draw}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]pub struct Orb{pub p:V,pub ready:u32}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct World{pub tick:u32,pub seed:u64,pub cars:Vec<Racer>,pub orbs:Vec<Orb>,#[serde(default)]pub projectiles:Vec<deck::Projectile>,pub result:Option<Result>,pub collisions:u32,pub friendly_pushes:u32,pub rescues:u32,#[serde(default)]pub push_outs:u32,#[serde(default)]pub knock_ins:u32,#[serde(default)]pub items_used:u32,#[serde(default)]pub weapon_hits:u32,#[serde(default)]pub duel:bool}
impl World{
 pub fn new(seed:u64,role:Role)->Self{let mut cars=vec![];for team in 0..2{for i in 0..5{let side=(team+(seed as usize&1))%2;let a=(i as f32-2.)*0.36+side as f32*std::f32::consts::PI+((seed%37)as f32)*0.17;let first=Role::ALL.iter().position(|r|*r==role).unwrap_or(0);cars.push(Racer::new(Role::ALL[(first+i)%5],team,V::new(a.cos()*12.,a.sin()*12.),(team*5+i)as u8));}}let orbs=(0..16).map(|i|{let a=i as f32*std::f32::consts::TAU/8.+(seed%100)as f32*0.03;Orb{p:V::new(a.cos(),a.sin())*if i<8{11.}else{20.},ready:0}}).collect();Self{tick:0,seed,cars,orbs,projectiles:Vec::new(),result:None,collisions:0,friendly_pushes:0,rescues:0,push_outs:0,knock_ins:0,items_used:0,weapon_hits:0,duel:false}}
 pub fn new_duel(seed:u64,role:Role)->Self{let mut w=Self::new(seed,role);w.duel=true;let mut slot=0usize;for i in 1..10{if i==5{continue;}let a=slot as f32*std::f32::consts::TAU/8.;let p=V::new(a.cos(),a.sin())*(LIMIT-0.1);let c=&mut w.cars[i];c.p=p;c.v=V::default();c.heading=p.unit();c.stun=u32::MAX;c.outside=true;slot+=1;}w}
 pub fn counts(&self)->[usize;2]{let mut n=[0;2];for(i,c)in self.cars.iter().enumerate(){if c.outside&&(!self.duel||i%5==0){n[c.team]+=1;}}n}
 // Assistance is attributed only after an actual boundary crossing, never for farming bumps.
 pub fn resolve(&mut self){if self.result.is_some(){return;}let mut pushes=vec![];let mut knocks=vec![];
 for c in &mut self.cars{let outside=c.p.len()>=SAFE;
 if c.outside&&!outside{c.returns+=1;if let Some((source,tick))=c.enemy_touch.take(){if self.tick.saturating_sub(tick)<=300{knocks.push(source);}}c.ally_touch=None;}
 if !c.outside&&outside{c.last_escape=self.tick;if let Some((source,tick))=c.ally_touch.take(){if self.tick.saturating_sub(tick)<=300{pushes.push(source);}}c.enemy_touch=None;}
 c.outside=outside;}
 for i in pushes{self.cars[i].pushes_out+=1;self.push_outs+=1;}for i in knocks{self.cars[i].knocks_in+=1;self.knock_ins+=1;}
 let required=if self.duel{1}else{5};let n=self.counts();self.result=if n[0]>=required&&n[1]>=required{Some(Result::Draw)}else if n[0]>=required{Some(Result::Blue)}else if n[1]>=required{Some(Result::Red)}else if self.tick>=MATCH_LIMIT{Some(Result::Draw)}else{None};}
 pub fn needs_help(&self,i:usize)->bool{let c=&self.cars[i];!c.outside&&(c.stun>0||c.hp<40.||(c.p.len()>R*0.55&&c.v.dot(c.p.unit())<1.2&&c.energy<36.))}
 /// Objective-first tactical hint. Read-only: never changes physics, rewards or AI decisions.
 pub fn tactical_hint(&self,i:usize)->&'static str{
  let Some(c)=self.cars.get(i)else{return "WAIT";};
  if self.result.is_some(){return "MATCH COMPLETE";}
  if self.duel{return if c.drift_charge>=0.82{"ALIGN / BOOST"}else{"BUILD MOMENTUM"};}
  let counts=self.counts();let enemy=1-c.team;
  let ally_help=self.cars.iter().enumerate().any(|(j,a)|j!=i&&a.team==c.team&&self.needs_help(j));
  if self.needs_help(i){return "REQUEST RESCUE";}
  if counts[enemy]==4&&matches!(c.role,Role::Ares|Role::Titan|Role::Nemesis)&&counts[c.team]<4{return "DENY FINAL ESCAPE";}
  if c.outside{return if ally_help{"RESCUE TEAMMATE"}else{"GUARD THE RIM"};}
  if c.drift_charge>=0.82{return "ALIGN / BOOST";}
  if c.drafting{return "HOLD DRAFT LINE";}
  if c.role==Role::Hephaestus&&ally_help{return "SUPPORT TEAMMATE";}
  if counts[c.team]==4{return "FINAL ESCAPE";}
  if c.upgrades<2{return "CONTEST CRYSTALS";}
  "BUILD MOMENTUM"
 }
 fn drafting_mask(&self)->[bool;10]{
  std::array::from_fn(|i|{
   let follower=&self.cars[i];
   if follower.outside||follower.stun>0||follower.p.len()>=R*0.98||surface_speed(follower.p,follower.v)<5.0{return false;}
   self.cars.iter().enumerate().any(|(j,leader)|{
    if j==i||leader.team!=follower.team||leader.outside||leader.stun>0{return false;}
    let delta=leader.p-follower.p;let distance=delta.len();
    if !(3.2..=8.0).contains(&distance){return false;}
    let forward=delta.dot(follower.heading)/distance;
    let heading_alignment=follower.heading.dot(leader.heading);
    let follower_speed=follower.v.dot(follower.heading);
    let leader_speed=leader.v.dot(leader.heading);
    forward>=0.78&&heading_alignment>=0.82&&follower_speed>=3.5&&leader_speed>=3.5
     &&(leader_speed-follower_speed).abs()<=3.5
     &&follower.v.unit().dot(leader.v.unit())>=0.84
   })
  })
 }
 pub fn contribution_score(&self,i:usize)->u32{
  let Some(c)=self.cars.get(i)else{return 0;};
  c.pushes_out.saturating_mul(6)
   .saturating_add(c.knocks_in.saturating_mul(6))
   .saturating_add(c.assists.saturating_mul(3))
   .saturating_add(c.perfect_drifts.saturating_mul(2))
   .saturating_add(c.deck.linked.saturating_mul(2))
   .saturating_add(c.deck.supported.saturating_mul(2))
   .saturating_add(c.deck.shots.saturating_sub(c.deck.supported)/2)
 }
 pub fn mvp(&self)->Option<usize>{
  let mut best:Option<(usize,u32,u8)>=None;
  for i in 0..self.cars.len(){
   if self.duel&&i%5!=0{continue;}
   let score=self.contribution_score(i);let stable_id=self.cars[i].seat_id;
   if best.is_none_or(|(_,top,top_id)|score>top||(score==top&&stable_id<top_id)){best=Some((i,score,stable_id));}
  }
  best.filter(|(_,score,_)|*score>0).map(|(slot,_,_)|slot)
 }
 fn offer(&mut self,i:usize){let c=&mut self.cars[i];if !c.choices.is_empty()||c.xp<3{return;}
  if c.upgrades==2&&c.weapon==Weapon::Stock{
   let options:Vec<Upgrade>=match c.role{
    Role::Ares=>vec![Upgrade::EquipScatter,Upgrade::EquipRepeater,Upgrade::EquipFlak,Upgrade::EquipRocket,Upgrade::EquipRail,Upgrade::EquipMortar,Upgrade::EquipPulseRing,Upgrade::EquipSpiral,Upgrade::EquipSeekerSwarm],
    Role::Phantom=>vec![Upgrade::EquipRepeater,Upgrade::EquipRail,Upgrade::EquipRocket,Upgrade::EquipDrone,Upgrade::EquipScatter,Upgrade::EquipHarpoon,Upgrade::EquipMagnet,Upgrade::EquipSpiral,Upgrade::EquipSeekerSwarm],
    Role::Titan=>vec![Upgrade::EquipScatter,Upgrade::EquipFlak,Upgrade::EquipMortar,Upgrade::EquipMine,Upgrade::EquipRocket,Upgrade::EquipRepeater,Upgrade::EquipPulseRing,Upgrade::EquipSpiral],
    Role::Nemesis=>vec![Upgrade::EquipRocket,Upgrade::EquipHarpoon,Upgrade::EquipMagnet,Upgrade::EquipMine,Upgrade::EquipEmp,Upgrade::EquipDrone,Upgrade::EquipRail,Upgrade::EquipSeekerSwarm,Upgrade::EquipSpiral],
    Role::Hephaestus=>vec![Upgrade::EquipRepair,Upgrade::EquipRescue,Upgrade::EquipDrone,Upgrade::EquipFlak,Upgrade::EquipHarpoon,Upgrade::EquipMortar,Upgrade::EquipPulseRing,Upgrade::EquipSeekerSwarm],
   };
   let n=(self.seed.wrapping_add(self.tick as u64*13).wrapping_add((i%5)as u64*31).wrapping_add(((i/5+(self.seed as usize&1))%2)as u64*17)%options.len()as u64)as usize;
   let mut choices=options;choices.rotate_left(n);choices.truncate(3);c.choices=choices;c.xp-=3;return;
  }
  if c.upgrades==3&&c.deck.slots.iter().any(|s|s.card!=deck::Card::Empty){c.choices=vec![Upgrade::EquipCannon,Upgrade::EquipRescue,Upgrade::EquipRelay];c.xp-=3;return;}
  if c.upgrades==5&&c.armor==Armor::Stock{c.choices=vec![Upgrade::Composite,Upgrade::Anchor,Upgrade::Reactive];c.xp-=3;return;}
  let track=c.upgrades as usize%2;let mut options:Vec<_>=Upgrade::ALL.into_iter().filter(|u|u.index()/4==track&&c.ranks[u.index()]<3).collect();if options.is_empty(){options=Upgrade::ALL.into_iter().filter(|u|c.ranks[u.index()]<3).collect();}if options.is_empty(){c.xp=0;return;}
  let n=(self.seed.wrapping_add(self.tick as u64*13).wrapping_add((i%5)as u64*31).wrapping_add(((i/5+(self.seed as usize&1))%2)as u64*17)%options.len()as u64)as usize;let mut choices=options;choices.rotate_left(n);choices.truncate(3);c.choices=choices;c.xp-=3;
 }
 fn orb_claim_rank(&self,racer:usize,orb:usize)->usize{
  let c=&self.cars[racer];let target=self.orbs[orb].p;let own=(target-c.p).len();
  self.cars.iter().enumerate().filter(|(j,o)|{
   if *j==racer||o.team!=c.team||o.outside||o.upgrades>=2{return false;}
   let side=(o.team+(self.seed as usize&1))%2;
   let salt=(self.seed.wrapping_mul(97).wrapping_add((*j%5)as u64*73).wrapping_add(side as u64*191)%997)as f32;
   let until=28.+(salt%17.)+if o.role==Role::Hephaestus{8.}else{0.};
   if self.tick as f32/60.>=until{return false;}
   let other=(target-o.p).len();other<own-0.01||((other-own).abs()<=0.01&&*j<racer)
  }).count()
 }
 pub fn intercept_point(enemy:V)->V{enemy.unit()*(enemy.len()+4.2).min(LIMIT-0.8)}
 pub fn bot(&self,i:usize)->Input{
 let c=&self.cars[i];let radial=if c.p.len()>0.1{c.p.unit()}else{c.heading};let r=c.p.len();let phase=self.tick as f32/60.;let side=(c.team+(self.seed as usize&1))%2;let salt=(self.seed.wrapping_mul(97).wrapping_add((i%5)as u64*73).wrapping_add(side as u64*191)%997)as f32;
 let ally=self.cars.iter().enumerate().filter(|(j,o)|*j!=i&&o.team==c.team&&!o.outside).min_by(|(_,a),(_,b)|(a.p-c.p).len().total_cmp(&(b.p-c.p).len()));
 let enemy=self.cars.iter().filter(|o|o.team!=c.team&&!o.outside).min_by(|a,b|(a.p-c.p).len().total_cmp(&(b.p-c.p).len()));
 let outside_enemy=self.cars.iter().filter(|o|o.team!=c.team&&o.outside).min_by(|a,b|(a.p-c.p).len().total_cmp(&(b.p-c.p).len()));let outside_threat=c.outside&&outside_enemy.is_some_and(|o|(o.p-c.p).len()<7.);let threat=outside_threat||enemy.is_some_and(|o|(o.p-c.p).len()<5.);
 let mut aim=radial;let mut tow=false;let mut hostile=false;let mut boost=false;let mut ram=false;let mut tactical_target=None;let mut turret_target=None;
 if c.outside{
  if let Some((_j,a))=ally{let d=(a.p-c.p).len();let reach=12.+2.*c.ranks[7]as f32+if matches!(c.role,Role::Nemesis|Role::Hephaestus){4.}else{0.};
   tow=d<reach&&c.p.len()>a.p.len()+1.;
   let rescuer=self.cars.iter().enumerate().filter(|(_,o)|o.team==c.team&&o.outside).map(|(j,_)|j).min()==Some(i);
   let stuck=self.tick.saturating_sub(c.last_escape)>720&&(self.needs_help(_j)||a.p.len()<R*0.45);
   if rescuer&&stuck&&(self.tick+(salt as u32)*13)%2100<270{aim=(a.p-c.p).unit();}else{let target=a.p.unit()*(SAFE+2.5);aim=((target-c.p)*0.8-c.v*0.6).cap(1.);}
  }else{aim=(radial*(SAFE+2.5)-c.p-c.v*0.7).cap(1.);}
 if outside_threat{let e=outside_enemy.unwrap();let tangent=V::new(-radial.z,radial.x);let away=(c.p-e.p).dot(tangent);let avoid=tangent*if away>=0.{1.}else{-1.};let edge=radial*((SAFE+5.-r)*0.75);aim=(avoid+edge).cap(1.);tow=false;boost=c.heading.dot(aim)>0.75&&c.energy>45.;}
 // One eligible interceptor, remaining allies continue their rescue and evasion policies.
 let counts=self.counts();let emergency=counts[1-c.team]==4;
 let team_intercept_target=self.cars.iter().filter(|o|o.team!=c.team&&o.outside&&o.p.len()<LIMIT-2.5).max_by(|a,b|{let score=|o:&Racer|o.p.len()-o.hp*0.025-(if o.shield>0{4.}else{0.});score(a).total_cmp(&score(b))});
 let nearby_help=ally.is_some_and(|(j,a)|self.needs_help(j)&&(a.p-c.p).len()<12.);
 let mut candidates:Vec<(usize,u8,f32)> =self.cars.iter().enumerate().filter(|(_,o)|o.team==c.team&&o.outside&&o.stun==0&&o.hp>35.&&(matches!(o.role,Role::Ares|Role::Titan)||emergency)).map(|(j,o)|(j,if matches!(o.role,Role::Ares|Role::Titan){0}else{1},team_intercept_target.map(|e|(o.p-e.p).len()).unwrap_or(1000.))).collect();
 candidates.sort_by(|a,b|a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)));
 let max_interceptors=if emergency&&!nearby_help{2}else{1};
 let intercept_rank=candidates.iter().take(max_interceptors).position(|(j,_,_)|*j==i);
 let eligible=intercept_rank.is_some();
 if eligible&&counts[c.team]>=2&&(emergency||!nearby_help){
  if let Some(e)=team_intercept_target{
   let dist=(e.p-c.p).len();if dist<(if emergency{24.}else{15.}){
    let er=e.p.unit();let outer=(c.p-e.p).dot(er)>1.8;let hit=(e.p-c.p).unit();
    let goal=Self::intercept_point(e.p);let tangent=V::new(-er.z,er.x);
    let side_base=if (c.p-e.p).dot(tangent)>=0.{1.}else{-1.};
    let side=if intercept_rank==Some(0){side_base}else{-side_base};
    let approach=if !outer&&dist<6.{goal+tangent*5.*side}else{goal};
    aim=if outer&&dist<7.5&&hit.dot(er)< -0.35{hit}else{(approach-c.p-c.v*0.25).unit()};
    tow=false;hostile=false;turret_target=Some(hit);
    boost=outer&&dist<7.5&&dist>3.2&&hit.dot(er)< -0.35&&c.heading.dot(hit)>0.82&&c.energy>40.;
    if c.hp<45.&&!emergency{aim=radial;boost=false;}
   }
  }
 }
 }else{
  // Seek crystals and fight in the basin before attempting the steep climb. No global escape lock.
  let gather_until=28.+(salt%17.)+if c.role==Role::Hephaestus{8.}else{0.};
  let gather=phase<gather_until&&c.upgrades<2;
  if gather{
   let orb=self.orbs.iter().enumerate().filter(|(_,o)|o.ready<=self.tick&&o.p.len()<R*0.76).map(|(index,o)|{let score=(o.p-c.p).len()+self.orb_claim_rank(i,index)as f32*12.+((o.p.z*0.11+salt*0.07).sin()+1.)*1.5;(o,score)}).min_by(|a,b|a.1.total_cmp(&b.1)).map(|(o,_)|o);if let Some(o)=orb{aim=(o.p-c.p-c.v*0.45).unit();}else{let ang=phase*0.22+salt*0.1;aim=(V::new(ang.cos(),ang.sin())*13.-c.p).unit();}
   if let Some(e)=enemy{if (e.p-c.p).len()<8.&&matches!(c.role,Role::Titan|Role::Ares){aim=(e.p-c.p).unit();ram=threat;}}
  }else{
   let progress=c.v.dot(radial);
   let retreat=(r>R*0.60&&progress<1.0&&c.cd[0]>60&&c.energy<45.)||(r>R*0.77&&progress<0.5&&c.cd[0]>60);
   if retreat{aim=radial*(-1.);}else{let drift_setup=c.drift_charge<0.82&&r>R*0.35&&r<R*0.78&&progress>1.2;let offset=(salt*0.03+phase*1.10).sin()*if drift_setup{0.42}else{0.20};aim=(radial+V::new(-radial.z,radial.x)*offset).unit();}
   boost=!retreat&&r>R*0.48&&r<R&&c.heading.dot(radial)>0.70&&(progress>2.2||c.drift_charge>=0.82);
   hostile=!tow&&matches!(c.role,Role::Nemesis)&&outside_enemy.is_some_and(|o|(o.p-c.p).len()<10.&&r<o.p.len()-3.);ram=enemy.is_some_and(|o|(o.p-c.p).len()<if c.weapon==Weapon::Pulse{6.3}else{5.}&&(o.p-c.p).unit().dot(c.heading)>0.4);
   if matches!(c.role,Role::Hephaestus|Role::Nemesis){tow=ally.is_some_and(|(_,a)|r>a.p.len()+3.&&(a.p-c.p).len()<12.);}if !tow&&matches!(c.role,Role::Nemesis)&&self.counts()[1-c.team]>=3{if let Some((j,e))=self.cars.iter().enumerate().filter(|(_,o)|o.team!=c.team&&o.outside&&(o.p-c.p).len()<12.&&o.p.len()>r+2.&&(c.p-o.p).dot(o.p.unit())< -1.).min_by(|(_,a),(_,b)|(a.p-c.p).len().total_cmp(&(b.p-c.p).len())){hostile=true;tactical_target=Some(j);turret_target=Some((e.p-c.p).unit());}}
  }
 }
 // Keep bots near their preferred weapon band without sacrificing the escape objective.
 if !c.outside&&self.tick>40*60&&r<R*0.72{if let(Some(e),Some(preferred))=(enemy,c.deck.preferred_range()){let delta=e.p-c.p;let distance=delta.len();if distance>preferred+3.0{aim=(aim*0.72+delta.unit()*0.28).unit();}else if distance<preferred-3.0&&preferred>12.0&&matches!(c.role,Role::Phantom|Role::Nemesis|Role::Hephaestus){let tangent=V::new(-radial.z,radial.x);aim=(aim*0.82-delta.unit()*0.10+tangent*0.08).unit();}}}
 let (swap,forge,fuse)=if self.tick%15==i as u32{c.deck.bot_edit(c.role)}else{(None,None,None)};
 let support_aim=ally.and_then(|(j,a)|if c.deck.slots.iter().any(|s|s.card==deck::Card::Rescue&&s.cd<60)&&c.p.len()>a.p.len()+2.&&(c.p-a.p).dot(a.p.unit())>0.5&&(a.p-c.p).len()<9.5&&self.needs_help(j){Some((a.p-c.p).unit())}else{None});
 let repair=c.hp<48.&&c.stun==0;let nitro=!c.outside&&r>R*0.5&&c.energy<29.&&c.v.dot(radial)>1.5;
 let mut extra=[false;4];let mut item_target=None;
 if c.item_cd==0 {
  if c.stun>0&&c.supplies[1]>0{extra[1]=true;}
  else if c.stun==0&&!repair&&!nitro {
   let stuck=!c.outside&&r>R*0.55&&r<R*0.98&&c.v.dot(radial)<1.2&&c.grip_ticks<30;
   let supply_ally=self.cars.iter().enumerate().filter(|(j,o)|*j!=i&&o.team==c.team&&(o.p-c.p).len()<=8.&&o.energy<o.capacity()-35.).min_by(|(_,a),(_,b)|a.energy.total_cmp(&b.energy));
   if c.supplies[0]>0&&stuck{extra[0]=true;}
   else if c.supplies[2]>0&&!tow&&!hostile&&tactical_target.is_none()&&supply_ally.is_some(){if let Some((j,_))=supply_ally{extra[2]=true;item_target=Some(j);}}
   else if c.supplies[3]>0&&threat&&c.smoke_ticks<45{extra[3]=true;}
  }
 }
 Input{drive:aim,boost,ram:false,shield:threat,tow,tow_enemy:hostile,target:tactical_target.or(item_target),ping:false,extra,aim:turret_target.or(support_aim).or_else(||self.cars.iter().filter(|o|o.team!=c.team).min_by(|a,b|(a.p-c.p).len().total_cmp(&(b.p-c.p).len())).map(|o|(o.p-c.p).unit())),swap,forge,fuse,repair,nitro,choice:if c.choices.is_empty(){None}else{Some(c.choices.iter().position(|u|match c.role{Role::Ares|Role::Titan=>matches!(u,Upgrade::EquipCannon|Upgrade::EquipScatter|Upgrade::EquipFlak|Upgrade::EquipRocket|Upgrade::EquipRepeater|Upgrade::EquipMortar|Upgrade::EquipMine|Upgrade::Bumper|Upgrade::Anchor|Upgrade::Grip|Upgrade::Boost|Upgrade::Engine),Role::Phantom|Role::Nemesis=>matches!(u,Upgrade::EquipRelay|Upgrade::EquipRepeater|Upgrade::EquipRail|Upgrade::EquipRocket|Upgrade::EquipDrone|Upgrade::EquipHarpoon|Upgrade::EquipMagnet|Upgrade::EquipMine|Upgrade::EquipEmp|Upgrade::Pulse|Upgrade::Reactive|Upgrade::Grip|Upgrade::Boost|Upgrade::Engine),Role::Hephaestus=>matches!(u,Upgrade::EquipRepair|Upgrade::EquipRescue|Upgrade::EquipDrone|Upgrade::EquipFlak|Upgrade::EquipHarpoon|Upgrade::EquipMortar|Upgrade::Hook|Upgrade::Composite|Upgrade::Grip|Upgrade::Boost|Upgrade::Engine)}).unwrap_or(0))}}
 }
 // Apply exactly one valid pending choice. Keep progression independent of physics.
 fn apply_upgrade(c:&mut Racer,choice:Option<usize>){
  let Some(u)=choice.and_then(|k|c.choices.get(k).copied())else{return;};let before=c.upgrades;
  let card=match u{Upgrade::EquipScatter=>Some(deck::Card::Scatter),Upgrade::EquipRepeater=>Some(deck::Card::Repeater),Upgrade::EquipFlak=>Some(deck::Card::Flak),Upgrade::EquipRocket=>Some(deck::Card::Rocket),Upgrade::EquipRail=>Some(deck::Card::Rail),Upgrade::EquipMortar=>Some(deck::Card::Mortar),Upgrade::EquipHarpoon=>Some(deck::Card::Harpoon),Upgrade::EquipMagnet=>Some(deck::Card::Magnet),Upgrade::EquipMine=>Some(deck::Card::Mine),Upgrade::EquipEmp=>Some(deck::Card::Emp),Upgrade::EquipDrone=>Some(deck::Card::Drone),Upgrade::EquipRepair=>Some(deck::Card::Repair),Upgrade::EquipPulseRing=>Some(deck::Card::Pulse),Upgrade::EquipSpiral=>Some(deck::Card::Spiral),Upgrade::EquipSeekerSwarm=>Some(deck::Card::SeekerSwarm),_=>None};
  if let Some(card)=card{c.deck.acquire(card);c.upgrades+=1;}else{match u{
   Upgrade::EquipCannon=>{c.deck.acquire(deck::Card::Cannon);c.upgrades+=1;},Upgrade::EquipRescue=>{c.deck.acquire(deck::Card::Rescue);c.upgrades+=1;},Upgrade::EquipRelay=>{c.deck.acquire(deck::Card::Relay);c.upgrades+=1;},
   Upgrade::Bumper=>{c.weapon=Weapon::Bumper;c.deck.acquire(deck::Card::Scatter);c.upgrades+=1;},Upgrade::Pulse=>{c.weapon=Weapon::Pulse;c.deck.acquire(deck::Card::Emp);c.upgrades+=1;},Upgrade::Hook=>{c.weapon=Weapon::Hook;c.deck.acquire(deck::Card::Harpoon);c.upgrades+=1;},
   Upgrade::Composite=>{c.armor=Armor::Composite;c.deck.acquire(deck::Card::Plating);c.upgrades+=1;},Upgrade::Anchor=>{c.armor=Armor::Anchor;c.deck.acquire(deck::Card::Plating);c.upgrades+=1;},Upgrade::Reactive=>{c.armor=Armor::Reactive;c.deck.acquire(deck::Card::Plating);c.upgrades+=1;},
   _=>{if c.ranks[u.index()]<3{c.ranks[u.index()]+=1;c.upgrades+=1;if c.upgrades==1{c.deck.acquire(deck::Card::Relay);}else if c.upgrades==7{c.deck.acquire(deck::Card::Scatter);}}}
  }}
  if c.upgrades>before{c.deck.grant();}c.choices.clear();
 }
 pub fn step(&mut self,inputs:[Input;10]){if self.result.is_some(){return;}self.tick+=1;let overtime=(self.tick.saturating_sub(60*100)as f32/(60.*80.)).min(3.);let drafting=self.drafting_mask();
 for i in 0..10 {
  let a=inputs[i];
  let c=&mut self.cars[i];
  c.drafting=drafting[i];if drafting[i]{c.draft_ticks=c.draft_ticks.saturating_add(1);}
  Self::apply_upgrade(c,a.choice);

 for cd in &mut c.cd{*cd=cd.saturating_sub(1);}c.shield=c.shield.saturating_sub(1);let recovering=c.stun==1;c.stun=c.stun.saturating_sub(1);if recovering{c.hp=65.;}c.ram_window=c.ram_window.saturating_sub(1);c.item_cd=c.item_cd.saturating_sub(1);c.grip_ticks=c.grip_ticks.saturating_sub(1);c.smoke_ticks=c.smoke_ticks.saturating_sub(1);c.jam_ticks=c.jam_ticks.saturating_sub(1);if a.ping&&self.tick>=c.ping_until{c.ping_until=self.tick+300;}if a.extra[1]&&c.supplies[1]>0&&c.item_cd==0&&c.stun>0{c.supplies[1]-=1;c.stun=0;c.hp=c.hp.max(50.);c.item_cd=300;self.items_used+=1;}c.energy=(c.energy+DT*if c.outside{3.}else{4.5+2.0*overtime+if drafting[i]{0.75}else{0.}}).min(c.capacity());if c.stun==0&&c.item_cd==0{if a.repair&&c.repair>0&&c.hp<100.{c.repair-=1;c.hp=(c.hp+35.).min(100.);c.item_cd=300;self.items_used+=1;}else if a.nitro&&c.nitro>0&&c.energy<c.capacity()-5.{c.nitro-=1;c.energy=(c.energy+35.).min(c.capacity());c.item_cd=300;self.items_used+=1;}else if a.extra[0]&&c.supplies[0]>0{c.supplies[0]-=1;c.grip_ticks=240;c.item_cd=300;self.items_used+=1;}else if a.extra[3]&&c.supplies[3]>0{c.supplies[3]-=1;c.smoke_ticks=180;c.item_cd=300;self.items_used+=1;}}
 let d=if c.stun==0&&a.drive.x.is_finite()&&a.drive.z.is_finite(){a.drive.cap(1.)}else{V::default()};if d.len()>0.05{let current=c.heading.z.atan2(c.heading.x);let target=d.z.atan2(d.x);let turn=(target-current+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI;let angle=current+turn.clamp(-0.075,0.075);c.heading=V::new(angle.cos(),angle.sin());}
 let(_,power,max)=c.role.stats();let g=gradient(c.p);let metric=1.+g.dot(g);let lateral=c.v-c.heading*c.v.dot(c.heading);
 // Friction-limited drive, tangent projection, slope gravity and centripetal constraint.
 let mu=0.24+0.095*c.ranks[1]as f32+overtime*0.85+if c.grip_ticks>0{0.24}else{0.};
 let traction_limit=if c.p.len()>=R{power}else{mu*9.81/metric.sqrt()};
 let drive_power=(power*(1.+0.12*c.ranks[0]as f32)+overtime*3.).min(traction_limit)*if c.jam_ticks>0{0.72}else{1.};
 let alignment=c.heading.dot(d).max(0.);
 let force=tangent_impulse(c.p,c.heading,drive_power*d.len()*alignment);
 let gravity=g*(-(9.81+curvature(c.p,c.v))/metric);
 let side=if c.p.len()>=R{2.4}else{0.32+0.08*c.ranks[1]as f32};
 let acceleration=force+gravity-lateral*side-c.v*if d.len()<0.05&&c.outside{3.0}else{0.065};
 c.v=c.v+acceleration*DT;
 let speed_before_boost=surface_speed(c.p,c.v);let forward_speed=c.v.dot(c.heading);
 let lateral_speed=(c.v-c.heading*forward_speed).len();let slip_ratio=(lateral_speed/speed_before_boost.max(0.5)).clamp(0.,1.);
 let drift_window=c.stun==0&&!c.outside&&c.p.len()<R*0.98&&speed_before_boost>=5.0&&forward_speed.abs()>=2.0&&slip_ratio>=0.28;
 if drift_window{
  let role_factor=match c.role{Role::Phantom=>1.15,Role::Titan=>0.90,_=>1.0};
  let draft_factor=if drafting[i]{1.20}else{1.0};
  c.drift_charge=(c.drift_charge+DT*(0.12+slip_ratio*0.42)*role_factor*draft_factor).min(1.0);
 }else if !(a.boost&&c.cd[0]==0&&c.energy>=28.){
  let decay=if c.outside||c.stun>0{0.90}else if drafting[i]{0.20}else{0.40};
  c.drift_charge=(c.drift_charge-DT*decay).max(0.0);
 }
 if c.stun==0&&a.boost&&c.cd[0]==0&&c.energy>=28.{
  let charge=c.drift_charge;let perfect=charge>=0.82;
  c.energy-=28.;
  let base_cooldown=if c.role==Role::Phantom{360u32}else{420u32};
  c.cd[0]=if perfect{base_cooldown.saturating_sub(45)}else{base_cooldown};
  if perfect{c.energy=(c.energy+4.).min(c.capacity());c.perfect_drifts=c.perfect_drifts.saturating_add(1);c.perfect_drift_until=self.tick+36;}
  let impulse=4.0+1.5*c.ranks[4]as f32+overtime*1.2+1.6*charge;
  c.v=c.v+tangent_impulse(c.p,c.heading,impulse);
  c.drift_charge=0.;
 }
 if c.stun==0&&a.ram&&c.cd[1]==0&&c.energy>=20.{c.energy-=20.;c.cd[1]=360;c.ram_window=24;c.v=c.v+tangent_impulse(c.p,c.heading,if c.role==Role::Titan{3.5}else{2.4}+1.0*c.ranks[5]as f32);}
 if c.stun==0&&a.shield&&c.cd[2]==0&&c.energy>=18.{c.energy-=18.;c.cd[2]=300;c.shield=90+24*c.ranks[6]as u32+if c.role==Role::Titan{30}else{0}+if c.armor==Armor::Reactive{30}else{0};}
 let speed=surface_speed(c.p,c.v);let cap=max+2.*c.ranks[0]as f32+overtime*3.+if c.perfect_drift_until>self.tick{1.0}else{0.0};if speed>cap{c.v=c.v*(cap/speed);}

 }
 deck::step(self,&inputs);
 // Supply transfer: consume only if a nearby ally can benefit.
 for i in 0..10{let c=&self.cars[i];if !inputs[i].extra[2]||c.supplies[2]==0||c.item_cd>0||c.stun>0{continue;}let target=(0..10).filter(|&j|(!self.duel||j%5==0)&&j!=i&&self.cars[j].team==c.team&&(self.cars[j].p-c.p).len()<=8.&&self.cars[j].energy<self.cars[j].capacity()-5.&&inputs[i].target.is_none_or(|t|t==j)).min_by(|&a,&b|self.cars[a].energy.total_cmp(&self.cars[b].energy));if let Some(j)=target{self.cars[j].energy=(self.cars[j].energy+30.).min(self.cars[j].capacity());self.cars[i].supplies[2]-=1;self.cars[i].item_cd=300;self.items_used+=1;}}
 // Repulsor is an enemy-only forward impulse, using the same ram cooldown.
 for i in 0..10{if self.duel&&i%5!=0{continue;}if self.cars[i].weapon!=Weapon::Pulse||self.cars[i].ram_window!=24{continue;}let p=self.cars[i].p;let heading=self.cars[i].heading;let team=self.cars[i].team;for j in 0..10{if self.duel&&j%5!=0{continue;}let c=&mut self.cars[j];let d=c.p-p;let r=d.len();if c.team==team||r>6.5||r<0.01||d.unit().dot(heading)<0.40{continue;}let impulse=tangent_impulse(c.p,d,3.0*(1.-r/9.))*if c.shield>0{0.45}else{1.};c.v=c.v+impulse;if impulse.dot(c.p.unit())< -0.3{c.enemy_touch=Some((i,self.tick));c.ally_touch=None;}self.weapon_hits+=1;}}
 // Explicit ally/hostile tow modes: no teleport and no automatic friendly-fire fallback.
 for i in 0..10{if !(inputs[i].tow||inputs[i].tow_enemy)||self.cars[i].stun>0||self.cars[i].cd[3]>0||self.cars[i].energy<22.{continue;}let c=&self.cars[i];let reach=12.+2.*c.ranks[7]as f32+if matches!(c.role,Role::Nemesis|Role::Hephaestus){4.}else{0.}+if c.weapon==Weapon::Hook{5.}else{0.};let hostile=inputs[i].tow_enemy&&!inputs[i].tow;let target=(0..10).filter(|j|(!self.duel||*j%5==0)&&*j!=i&&(self.cars[*j].team!=c.team)==hostile&&(!hostile||self.cars[*j].smoke_ticks==0)&&inputs[i].target.is_none_or(|t|t==*j)&&(self.cars[*j].p-c.p).len()<reach).min_by(|a,b|{let score=|j:usize|(self.cars[j].p-c.p).len()+if !hostile&&self.cars[j].outside{100.}else{0.};score(*a).total_cmp(&score(*b))});if let Some(j)=target{let same=self.cars[j].team==c.team;let impulse=tangent_impulse(self.cars[j].p,c.p-self.cars[j].p,if c.role==Role::Hephaestus{6.5}else{4.5}+c.ranks[7]as f32);let resist=if self.cars[j].shield>0&&!same{0.35}else{1.};let radial=impulse.dot(self.cars[j].p.unit());self.cars[j].v=self.cars[j].v+impulse*resist;if same&&radial>0.3{self.cars[j].ally_touch=Some((i,self.tick));self.cars[j].enemy_touch=None;}else if !same&&radial< -0.3{self.cars[j].enemy_touch=Some((i,self.tick));self.cars[j].ally_touch=None;}self.cars[i].energy-=22.;self.cars[i].cd[3]=360;if same{self.cars[i].assists+=1;self.rescues+=1;}}}
 for c in &mut self.cars{c.p=c.p+c.v*DT;let r=c.p.len();if r>LIMIT{let n=c.p.unit();c.p=n*LIMIT;c.v=c.v-n*(c.v.dot(n).max(0.)*1.5);}}
 // Pairwise impulse and overlap correction. Friendly cars transmit momentum without HP damage.
 for i in 0..10{for j in i+1..10{if self.duel&&(i%5!=0||j%5!=0){continue;}let (left,right)=self.cars.split_at_mut(j);let a=&mut left[i];let b=&mut right[0];let delta=b.p-a.p;let l=delta.len();if l>=3.0{continue;}let n=if l>0.001{delta*(1./l)}else{V::new(1.,0.)};let ia=1./a.mass();let ib=1./b.mass();let overlap=3.0-l;a.p=a.p-n*(overlap*ia/(ia+ib));b.p=b.p+n*(overlap*ib/(ia+ib));let close=(a.v-b.v).dot(n);if close<=0.{continue;}let ally=a.team==b.team;let empowered=!ally&&((a.ram_window>0&&a.weapon==Weapon::Bumper)||(b.ram_window>0&&b.weapon==Weapon::Bumper));let impulse=(if empowered{1.525}else{1.22})*close/(ia+ib);let da=n*(-impulse*ia*if !ally&&a.shield>0{0.45}else{1.});let db=n*(impulse*ib*if !ally&&b.shield>0{0.45}else{1.});a.v=a.v+da;b.v=b.v+db;if close>2.{if ally{if da.dot(a.p.unit())>0.6{a.ally_touch=Some((j,self.tick));}if db.dot(b.p.unit())>0.6{b.ally_touch=Some((i,self.tick));}}else{if da.dot(a.p.unit())< -0.6{a.enemy_touch=Some((j,self.tick));}if db.dot(b.p.unit())< -0.6{b.enemy_touch=Some((i,self.tick));}}}if close>2.{self.collisions+=1;if ally{self.friendly_pushes+=1;}else{let dmg=(close-2.)*1.5;if a.stun==0{a.hp=(a.hp-dmg*a.armor.damage()*if a.shield>0{0.3}else{1.}).max(0.);}if b.stun==0{b.hp=(b.hp-dmg*b.armor.damage()*if b.shield>0{0.3}else{1.}).max(0.);}a.last_hit=self.tick;b.last_hit=self.tick;}}}}
 let first=(self.tick as usize+(self.seed as usize&1)*5)%10;for k in 0..10{let i=(k+first)%10;let c=&mut self.cars[i];if c.p.len()>LIMIT{c.p=c.p.unit()*LIMIT;}if c.hp<=0.&&c.stun==0{c.energy=c.energy.min(25.);c.stun=120;c.ram_window=0;}if c.p.len()<R&&self.tick%600==0{c.xp+=1;}for orb in &mut self.orbs{if self.tick>=orb.ready&&(orb.p-c.p).len()<2.6&&c.stun==0{orb.ready=self.tick+780;c.xp+=1;c.energy=(c.energy+14.).min(c.capacity());if c.xp%3==0{let supply=((self.tick as usize/780)+i)%4;c.supplies[supply]=(c.supplies[supply]+1).min(2);if c.repair<=c.nitro{c.repair=(c.repair+1).min(2);}else{c.nitro=(c.nitro+1).min(2);}}}}}
 for i in 0..10{self.offer(i);}self.resolve();
 }
 // Eight physically legal candidate controls. The short-horizon maximin rollout evaluates
 // each AI action against every plausible human response using the authoritative physics.
 fn duel_candidates(&self,actor:usize,opponent:usize,aggression:f32)->Vec<Input>{
  let c=&self.cars[actor];let enemy=&self.cars[opponent];let radial=if c.p.len()>0.1{c.p.unit()}else{c.heading};let tangent=V::new(-radial.z,radial.x);let toward=(enemy.p+enemy.v*0.30-c.p).unit();let distance=(enemy.p-c.p).len();
  let crystal=self.orbs.iter().filter(|o|o.ready<=self.tick).min_by(|a,b|(a.p-c.p).len().total_cmp(&(b.p-c.p).len())).map(|o|(o.p-c.p).unit()).unwrap_or(tangent);let preferred=c.deck.preferred_range().unwrap_or(10.);let engage=if distance>preferred+2.{toward}else if distance<preferred-2.&&preferred>12.{(toward*(-1.)+tangent*0.25).unit()}else{tangent};let dirs=[radial,(radial+tangent*0.62).unit(),(radial-tangent*0.62).unit(),engage,(engage+radial*0.48).unit(),crystal,tangent,radial*(-1.)];
  dirs.into_iter().map(|drive|{
   let attack=distance<preferred+4.0&&distance>preferred*0.45&&drive.dot(toward)>0.42;let pressure=aggression.clamp(0.,1.);let stuck=!c.outside&&c.p.len()>R*0.55&&c.p.len()<SAFE&&c.v.dot(radial)<1.2&&c.grip_ticks<30;let mut extra=[false;4];extra[0]=stuck&&c.supplies[0]>0;extra[1]=c.stun>0&&c.supplies[1]>0&&c.item_cd==0;extra[3]=distance<8.0&&c.supplies[3]>0&&c.smoke_ticks<45&&c.item_cd==0;let choice=if c.choices.is_empty(){None}else{Some(c.choices.iter().position(|u|match c.role{Role::Ares|Role::Titan=>matches!(u,Upgrade::EquipCannon|Upgrade::EquipScatter|Upgrade::EquipFlak|Upgrade::EquipRocket|Upgrade::EquipRepeater|Upgrade::EquipMortar|Upgrade::EquipMine|Upgrade::Bumper|Upgrade::Anchor|Upgrade::Grip|Upgrade::Boost|Upgrade::Engine),Role::Phantom|Role::Nemesis=>matches!(u,Upgrade::EquipRelay|Upgrade::EquipRepeater|Upgrade::EquipRail|Upgrade::EquipRocket|Upgrade::EquipDrone|Upgrade::EquipHarpoon|Upgrade::EquipMine|Upgrade::EquipEmp|Upgrade::Pulse|Upgrade::Reactive|Upgrade::Grip|Upgrade::Boost|Upgrade::Engine),Role::Hephaestus=>matches!(u,Upgrade::EquipRepair|Upgrade::EquipRescue|Upgrade::EquipDrone|Upgrade::EquipFlak|Upgrade::EquipHarpoon|Upgrade::EquipMortar|Upgrade::Hook|Upgrade::Composite|Upgrade::Grip|Upgrade::Boost|Upgrade::Engine)}).unwrap_or(0))};let(swap,forge,fuse)=if c.deck.edit_cd==0{c.deck.bot_edit(c.role)}else{(None,None,None)};
   Input{drive,boost:c.cd[0]==0&&c.energy>=28.&&(drive.dot(radial)>0.55||(attack&&pressure>0.45)||c.drift_charge>=0.82&&drive.dot(radial)>0.78),ram:attack&&c.cd[1]==0&&c.energy>=20.&&pressure>0.25,shield:distance<7.5&&c.cd[2]==0&&c.energy>=18.,tow_enemy:distance<12.&&c.cd[3]==0&&c.energy>=22.&&drive.dot(toward)>0.35,repair:c.hp<48.&&c.repair>0&&c.item_cd==0,nitro:c.energy<28.&&c.nitro>0&&c.item_cd==0,extra,choice,swap,forge,fuse,target:Some(opponent),aim:Some(toward),..Default::default()}
  }).collect()
 }
 fn duel_value(&self,plan:u8,aggression:f32)->f32{
  match self.result{Some(Result::Red)=>return 100000.,Some(Result::Blue)=>return -100000.,Some(Result::Draw)=>return 0.,None=>{}}
  let ai=&self.cars[5];let human=&self.cars[0];let ar=ai.p.len();let hr=human.p.len();let av=ai.v.dot(if ar>0.1{ai.p.unit()}else{ai.heading});let hv=human.v.dot(if hr>0.1{human.p.unit()}else{human.heading});let distance=(ai.p-human.p).len();
  let preferred=ai.deck.preferred_range().unwrap_or(10.);let range_control=-(distance-preferred).abs()*0.055;let radial=(ar-hr)*9.0;let momentum=(av-hv)*2.1;let durability=(ai.hp-human.hp)*0.045+(ai.energy-human.energy)*0.025;let progression=(ai.xp as f32-human.xp as f32)*0.12+(ai.upgrades as f32-human.upgrades as f32)*0.7;
  let behind=hr>ar+0.8||hv>av+0.45;let pressure=if distance<12.0{(12.0-distance)*aggression.clamp(0.,1.)*0.42}else if behind&&distance<20.0{(20.0-distance)*aggression.clamp(0.,1.)*0.16}else{0.};
  let adaptive=if behind{-hv*2.4+pressure*1.2}else{ar*0.14+av*0.45};
  let plan_bias=match plan{0=>ar*0.14+av*0.45,1=>-hv*1.25+pressure,2=>-hv*1.9+pressure*1.6,3=>ai.hp*0.10-if distance<5.0{1.5}else{0.},4=>if (7.0..15.0).contains(&distance){1.0}else{-0.5},_=>adaptive};
  radial+momentum+durability+progression+range_control+plan_bias
 }
 pub fn bot_directed(&self,i:usize,plan:u8,aggression:f32,focus:Option<usize>)->Input{
  if i>=self.cars.len(){return Input::default();}
  if self.duel{return self.bot(i);}
  let mut out=self.bot(i);let c=&self.cars[i];let pressure=aggression.clamp(0.,1.);let side=(c.team+(self.seed as usize&1))%2;let salt=(self.seed.wrapping_mul(97).wrapping_add((i%5)as u64*73).wrapping_add(side as u64*191)%997)as f32;
  let selected=focus.filter(|j|*j<self.cars.len()&&*j!=i);
  match plan{
   0=>{if !c.outside{let radial=if c.p.len()>0.1{c.p.unit()}else{c.heading};let momentum=c.v.unit();let phase=self.tick as f32/60.;let drift_setup=c.drift_charge<0.82&&c.p.len()>R*0.35&&c.p.len()<R*0.78;let offset=(salt*0.03+phase*1.10).sin()*if drift_setup{0.42}else{0.20};out.drive=if drift_setup{(radial+V::new(-radial.z,radial.x)*offset).unit()}else{(radial*0.82+momentum*0.18).unit()};out.tow=false;out.tow_enemy=false;out.boost=out.boost||(c.p.len()>R*0.48&&c.v.dot(radial)>2.0&&c.heading.dot(radial)>0.72&&c.energy>42.)||(c.drift_charge>=0.82&&c.heading.dot(radial)>0.78&&c.energy>42.);}},
   1|6=>{let enemy=selected.filter(|j|self.cars[*j].team!=c.team&&self.cars[*j].outside).or_else(||self.cars.iter().enumerate().filter(|(_,e)|e.team!=c.team&&e.outside&&e.p.len()<LIMIT-1.).max_by(|(_,a),(_,b)|(a.p.len()-a.hp*0.02).total_cmp(&(b.p.len()-b.hp*0.02))).map(|(j,_)|j));if let Some(j)=enemy{let e=&self.cars[j];let delta=e.p-c.p;let distance=delta.len();let goal=Self::intercept_point(e.p);let radial=e.p.unit();let hit=delta.unit();let tangent=V::new(-radial.z,radial.x);let flank=if (c.p-e.p).dot(tangent)>=0.{1.}else{-1.};let approach=if distance<6.{goal+tangent*(4.0*flank)}else{goal};out.drive=(approach-c.p-c.v*0.22).unit();out.aim=Some(hit);out.target=Some(j);out.tow=false;out.tow_enemy=distance<12.+2.*c.ranks[7]as f32&&pressure>0.28;out.boost=out.boost||(distance<8.&&distance>3.2&&c.heading.dot(hit)>0.78&&pressure>0.55&&c.energy>40.);}},
   2=>{let enemy=selected.filter(|j|self.cars[*j].team!=c.team).or_else(||self.cars.iter().enumerate().filter(|(_,e)|e.team!=c.team).min_by(|(_,a),(_,b)|{let score=|e:&Racer|(e.p-c.p).len()-e.p.len().min(SAFE)*0.035+e.hp*0.015+if e.shield>0{3.0}else{0.};score(a).total_cmp(&score(b))}).map(|(j,_)|j));if let Some(j)=enemy{let e=&self.cars[j];let delta=e.p-c.p;let distance=delta.len();let hit=delta.unit();let preferred=c.deck.preferred_range().unwrap_or(8.);let tangent=V::new(-c.p.unit().z,c.p.unit().x);let goal=if distance>preferred+2.5{e.p+e.v*0.18}else if distance<preferred-2.5&&preferred>12.{c.p-hit*5.0+tangent*3.0}else{c.p+hit*0.5};out.drive=(goal-c.p).unit();out.aim=Some(hit);out.target=Some(j);out.tow=false;out.tow_enemy=e.outside&&distance<12.+2.*c.ranks[7]as f32&&pressure>0.32;out.shield=out.shield||(distance<7.5&&pressure>0.45&&c.cd[2]==0&&c.energy>=18.);out.boost=out.boost||(distance>4.&&distance<11.&&c.heading.dot(hit)>0.76&&pressure>0.62&&c.energy>40.);}},
   3=>{let ally=selected.filter(|j|self.cars[*j].team==c.team&&self.needs_help(*j)).or_else(||self.cars.iter().enumerate().filter(|(j,a)|*j!=i&&a.team==c.team&&self.needs_help(*j)).max_by(|(_,a),(_,b)|{let score=|x:&Racer|if x.stun>0{100.+x.p.len()}else{100.-x.hp+x.p.len()*0.4};score(a).total_cmp(&score(b))}).map(|(j,_)|j));if let Some(j)=ally{let a=&self.cars[j];let distance=(a.p-c.p).len();out.target=Some(j);out.tow_enemy=false;if c.outside&&!a.outside{out.tow=distance<16.&&pressure>0.2;}else if !c.outside&&!a.outside{out.drive=(a.p-c.p-c.v*0.12).unit();}if c.p.len()>a.p.len()+2.&&distance<9.5{out.aim=Some((a.p-c.p).unit());}}},
   4=>{if !c.outside&&c.upgrades<2{let orb=self.orbs.iter().enumerate().filter(|(_,o)|o.ready<=self.tick&&o.p.len()<R*0.76).min_by(|(ia,a),(ib,b)|{let score=|index:usize,o:&Orb|(o.p-c.p).len()+self.orb_claim_rank(i,index)as f32*12.+((o.p.z*0.11+salt*0.07).sin()+1.)*1.5;score(*ia,a).total_cmp(&score(*ib,b))}).map(|(_,o)|o);if let Some(o)=orb{out.drive=(o.p-c.p-c.v*0.35).unit();out.boost=false;out.tow=false;out.tow_enemy=false;}}},
   _=>{}
  }
  out.drive=out.drive.cap(1.);out
 }
 pub fn bot_duel(&self,plan:u8,aggression:f32)->Input{
  if !self.duel{return self.bot(5);}
  let ai=self.duel_candidates(5,0,aggression);let human=self.duel_candidates(0,5,0.85);let mut best=f32::NEG_INFINITY;let mut chosen=ai[0];
  for action in ai{let mut worst=f32::INFINITY;for response in &human{let mut sim=self.clone();let mut inputs=[Input::default();10];inputs[0]=*response;inputs[5]=action;for _ in 0..18{if sim.result.is_some(){break;}sim.step(inputs);}worst=worst.min(sim.duel_value(plan,aggression));}if worst>best{best=worst;chosen=action;}}
  chosen
 }
 pub fn bot_step(&mut self){if self.duel{let mut inputs=[Input::default();10];inputs[0]=self.bot(0);inputs[5]=self.bot_duel(0,0.55);self.step(inputs);}else{let inputs=std::array::from_fn(|i|self.bot(i));self.step(inputs);}}
}
#[cfg(test)]mod tests{use super::*;fn world()->World{World::new(1,Role::Ares)}
#[test]fn duel_mode_counts_only_the_two_active_drivers(){let mut w=World::new_duel(4,Role::Ares);assert_eq!(w.cars.len(),10);assert_eq!(w.counts(),[0,0]);assert!(w.cars.iter().enumerate().filter(|(i,_)|*i%5!=0).all(|(_,c)|c.outside&&c.stun==u32::MAX));w.cars[1].p=V::default();w.resolve();assert_eq!(w.counts(),[0,0]);}
#[test]fn duel_first_escape_wins_and_simultaneous_escape_draws(){let mut w=World::new_duel(4,Role::Ares);w.cars[0].p=V::new(SAFE+0.1,0.);w.resolve();assert_eq!(w.counts(),[1,0]);assert_eq!(w.result,Some(Result::Blue));let mut w=World::new_duel(4,Role::Ares);w.cars[0].p=V::new(SAFE+0.1,0.);w.cars[5].p=V::new(SAFE+0.1,0.);w.resolve();assert_eq!(w.result,Some(Result::Draw));}
#[test]fn duel_inactive_roster_members_cannot_block_or_collide_with_drivers(){let mut w=World::new_duel(5,Role::Ares);w.cars[0].p=V::new(0.,0.);w.cars[1].p=V::new(2.,0.);w.cars[1].outside=false;let before=w.cars[0].p;w.step([Input::default();10]);assert_eq!(w.collisions,0);assert!((w.cars[0].p-before).len()<0.001);}
#[test]fn duel_tow_cannot_lock_parked_legacy_teammates(){let mut w=World::new_duel(6,Role::Ares);w.cars[0].p=w.cars[1].p+V::new(-2.,0.);let mut inputs=[Input::default();10];inputs[0].tow=true;w.step(inputs);assert_eq!(w.cars[0].cd[3],0);assert_eq!(w.rescues,0);}
#[test]fn duel_minimax_returns_bounded_nonzero_legal_control(){let w=World::new_duel(12,Role::Phantom);let a=w.bot_duel(2,0.7);assert!(a.drive.len()<=1.0001);assert!(a.drive.x.is_finite()&&a.drive.z.is_finite());assert_eq!(a.target,Some(0));}
#[test]fn duel_minimax_is_deterministic(){let a=World::new_duel(19,Role::Titan);let b=World::new_duel(19,Role::Titan);assert_eq!(a.bot_duel(1,0.6).drive,b.bot_duel(1,0.6).drive);}
#[test]fn duel_minimax_replans_over_a_real_time_window_without_touching_parked_cars(){let mut w=World::new_duel(23,Role::Ares);let mut ai=Input::default();let mut next=0;for _ in 0..60*30{if w.result.is_some(){break;}if w.tick>=next{ai=w.bot_duel(5,0.6);next=w.tick+12;}let mut inputs=[Input::default();10];inputs[0]=w.bot(0);inputs[5]=ai;w.step(inputs);}assert!(w.cars[1..5].iter().chain(w.cars[6..10].iter()).all(|c|c.stun>0));assert!(w.cars[0].p.x.is_finite()&&w.cars[5].p.x.is_finite());}
#[test]fn orb_claim_rank_reserves_nearest_resource_for_nearest_teammate(){let mut w=world();for c in &mut w.cars{c.p=V::new(50.,50.);c.upgrades=0;c.outside=false;}w.cars[0].p=V::new(0.,0.);w.cars[1].p=V::new(0.,5.);w.cars[2].team=1;w.orbs[0].p=V::new(0.,2.);assert_eq!(w.orb_claim_rank(0,0),0);assert_eq!(w.orb_claim_rank(1,0),1);w.cars[0].p=V::new(0.,3.);w.cars[1].p=V::new(0.,3.);assert_eq!(w.orb_claim_rank(0,0),0);assert_eq!(w.orb_claim_rank(1,0),1);w.cars[0].upgrades=2;assert_eq!(w.orb_claim_rank(1,0),0);}
#[test]fn strategic_directives_keep_controls_finite_and_bounded(){let w=world();for i in 0..10{for plan in 0..=6{let a=w.bot_directed(i,plan,1.7,Some((i+1)%10));assert!(a.drive.x.is_finite()&&a.drive.z.is_finite());assert!(a.drive.len()<=1.0001);}}}
#[test]fn strategic_intercept_rejects_friendly_focus(){let mut w=world();w.cars[0].p=V::new(0.,0.);w.cars[1].p=V::new(SAFE+1.,2.);w.cars[1].outside=true;w.cars[5].p=V::new(SAFE+2.,0.);w.cars[5].outside=true;let a=w.bot_directed(0,1,0.9,Some(1));assert_eq!(a.target,Some(5));}
#[test]fn strategic_rescue_prioritizes_needy_teammate(){let mut w=world();w.cars[0].p=V::new(SAFE+3.,0.);w.cars[0].outside=true;w.cars[1].p=V::new(SAFE-7.,0.);w.cars[1].stun=30;let a=w.bot_directed(0,3,0.8,Some(1));assert_eq!(a.target,Some(1));assert!(a.tow);}
#[test]fn strategic_attack_focuses_selected_enemy(){let mut w=world();w.cars[0].p=V::new(0.,0.);w.cars[5].p=V::new(6.,0.);let a=w.bot_directed(0,2,0.9,Some(5));assert_eq!(a.target,Some(5));assert!(a.aim.is_some());}
#[test]fn intercept_targets_outer_shoulder_with_boundary_margin(){let e=V::new(SAFE+1.,0.);let p=World::intercept_point(e);assert!(p.x>e.x+3.);assert!(p.len()<=LIMIT-0.79);let e=V::new(0.,LIMIT-0.1);let p=World::intercept_point(e);assert!(p.len()<=LIMIT-0.79);}
#[test]fn emergency_breakout_elects_two_outer_interceptors(){let mut w=world();w.cars[0].p=V::new(45.,0.);w.cars[2].p=V::new(45.,2.);w.cars[5].p=V::new(39.5,0.);w.cars[6].p=V::new(39.5,3.);w.cars[7].p=V::new(39.5,-3.);w.cars[8].p=V::new(37.5,6.);for i in 5..9{w.cars[i].outside=true;}w.cars[0].outside=true;w.cars[2].outside=true;assert_eq!(w.counts(),[2,4]);let a=w.bot(0);let b=w.bot(2);assert!(a.drive.dot(w.cars[0].p.unit())< -0.2);assert!(b.drive.dot(w.cars[2].p.unit())< -0.2);}
#[test]fn bots_use_consumables_for_stun_slope_team_and_threat(){let mut w=world();w.cars[0].stun=30;w.cars[0].supplies[1]=1;assert!(w.bot(0).extra[1]);w.cars[0].stun=0;w.cars[0].p=V::new(27.,0.);w.cars[0].v=V::default();w.cars[0].supplies[0]=1;w.cars[0].supplies[1]=0;assert!(w.bot(0).extra[0]);w.cars[0].p=V::default();w.cars[0].supplies[0]=0;w.cars[0].supplies[2]=1;w.cars[1].p=V::new(4.,0.);w.cars[1].energy=0.;let share=w.bot(0);assert!(share.extra[2]);assert_eq!(share.target,Some(1));w.cars[0].supplies[2]=0;w.cars[0].supplies[3]=1;w.cars[5].p=V::new(4.,0.);assert!(w.bot(0).extra[3]);}
#[test]fn valid_upgrade_grants_once_invalid_keeps_offer(){let mut w=world();let c=&mut w.cars[0];c.choices=vec![Upgrade::Engine];let before=c.deck.points;World::apply_upgrade(c,Some(9));assert_eq!(c.choices,vec![Upgrade::Engine]);assert_eq!(c.deck.points,before);World::apply_upgrade(c,Some(0));assert_eq!(c.deck.points,before+1);assert_eq!(c.ranks[0],1);assert!(c.choices.is_empty());World::apply_upgrade(c,Some(0));assert_eq!(c.deck.points,before+1);}
#[test]fn individual_escape_not_win(){let mut w=world();w.cars[0].p=V::new(SAFE+1.,0.);w.resolve();assert_eq!(w.counts(),[1,0]);assert_eq!(w.result,None);}
#[test]fn all_five_same_team_required(){let mut w=world();for i in 0..4{w.cars[i].p=V::new(SAFE+1.,0.);}w.cars[5].p=V::new(-SAFE-1.,0.);w.resolve();assert_eq!(w.counts(),[4,1]);assert_eq!(w.result,None);w.cars[4].p=V::new(SAFE+1.,0.);w.resolve();assert_eq!(w.result,Some(Result::Blue));}
#[test]fn return_revokes_escape(){let mut w=world();w.cars[0].p=V::new(SAFE+1.,0.);w.resolve();w.cars[0].p=V::new(R-1.,0.);w.resolve();assert_eq!(w.counts(),[0,0]);assert_eq!(w.cars[0].returns,1);}
#[test]fn simultaneous_draw(){let mut w=world();for c in &mut w.cars{c.p=V::new(SAFE+1.,0.);}w.resolve();assert_eq!(w.result,Some(Result::Draw));}
#[test]fn friend_push_no_damage(){let mut w=world();w.cars[0].p=V::new(0.,0.);w.cars[1].p=V::new(2.8,0.);w.cars[0].v=V::new(12.,0.);for i in 2..10{w.cars[i].p=V::new(0.,10.+i as f32*3.2);}w.step([Input::default();10]);assert_eq!(w.cars[0].hp,100.);assert_eq!(w.cars[1].hp,100.);assert!(w.cars[1].v.x>0.);assert!(w.friendly_pushes>0);}
#[test]fn tow_can_rescue_from_outside(){let mut w=world();w.cars[0].p=V::new(SAFE+2.,0.);w.cars[1].p=V::new(R-2.,0.);w.resolve();let mut a=[Input::default();10];a[0].tow=true;w.step(a);assert!(w.cars[1].v.x>0.);assert_eq!(w.rescues,1);}
#[test]fn upgrades_live_and_separate(){let mut w=world();w.cars[0].xp=3;w.step([Input::default();10]);assert!(w.cars[0].choices.iter().all(|u|u.index()<4));let mut a=[Input::default();10];a[0].choice=Some(0);w.cars[0].xp=3;w.step(a);assert_eq!(w.tick,2);assert_eq!(w.cars[0].car_level(),2);assert!(w.cars[0].choices.iter().all(|u|u.index()>=4));}
#[test]fn full_red_team_wins_even_if_blue_has_four(){let mut w=world();for i in 0..10{if i!=4{w.cars[i].p=V::new(SAFE+1.,0.);}}w.resolve();assert_eq!(w.counts(),[4,5]);assert_eq!(w.result,Some(Result::Red));}
#[test]fn respawn_does_not_eliminate(){let mut w=world();w.cars[0].hp=0.;w.step([Input::default();10]);assert_eq!(w.cars.len(),10);assert!(w.cars[0].stun>0);assert!(!w.cars[0].outside);assert_eq!(w.result,None);}
#[test]fn steering_can_reverse(){let mut w=world();let heading=w.cars[0].heading;let mut a=[Input::default();10];a[0].drive=heading*(-1.);for _ in 0..60{w.step(a);}assert!(w.cars[0].heading.dot(heading)< -0.8);}
#[test]fn mirrored_rosters_have_same_roles(){for role in Role::ALL{let w=World::new(7,role);for i in 0..5{assert_eq!(w.cars[i].role,w.cars[i+5].role);assert!((w.cars[i].p+w.cars[i+5].p).len()<0.001);}}}
#[test]fn steep_ice_rejects_stationary_full_throttle(){let mut w=world();let p=V::new(R-2.,0.);w.cars[0].p=p;w.cars[0].heading=V::new(1.,0.);let mut a=[Input::default();10];a[0].drive=V::new(1.,0.);w.step(a);assert!(w.cars[0].v.x<0.);}
#[test]fn surface_velocity_includes_vertical_speed(){let p=V::new(R-1.,0.);assert!(surface_speed(p,V::new(3.,0.))>6.);}
#[test]fn no_instant_bot_match(){let mut w=world();for _ in 0..1200{w.bot_step();}assert_eq!(w.result,None);assert_eq!(w.tick,1200);}
#[test]fn knockout_does_not_teleport_from_outside(){let mut w=world();w.cars[0].p=V::new(SAFE+3.,0.);w.cars[0].hp=0.;w.resolve();w.step([Input::default();10]);assert!(w.cars[0].outside);assert!(w.cars[0].stun>0);assert_eq!(w.counts()[0],1);}
#[test]fn enemy_tow_can_pull_outside_racer_back(){let mut w=world();w.cars[0].p=V::new(R-2.,0.);w.cars[5].p=V::new(SAFE+0.1,0.);w.resolve();let mut a=[Input::default();10];a[0].tow_enemy=true;w.step(a);for _ in 0..45{w.step([Input::default();10]);}assert!(!w.cars[5].outside);assert_eq!(w.cars[0].knocks_in,1);}
#[test]fn friend_collision_can_push_across_rim(){let mut w=world();w.cars[0].p=V::new(SAFE-3.05,0.);w.cars[1].p=V::new(SAFE-0.15,0.);w.cars[0].v=V::new(12.,0.);w.resolve();for _ in 0..30{w.step([Input::default();10]);}assert!(w.cars[1].outside);assert!(w.cars[0].pushes_out>0);}
#[test]fn consumables_are_finite_and_share_cooldown(){let mut w=world();w.cars[0].hp=40.;w.cars[0].energy=10.;let mut a=[Input::default();10];a[0].repair=true;a[0].nitro=true;w.step(a);assert_eq!(w.cars[0].repair,0);assert_eq!(w.cars[0].hp,75.);assert_eq!(w.cars[0].nitro,1);w.step(a);assert_eq!(w.items_used,1);}
#[test]fn disruptor_can_draft_magnet_for_a_real_follow_up_combo(){let mut c=Racer::new(Role::Nemesis,0,V::default(),0);c.choices=vec![Upgrade::EquipMagnet];World::apply_upgrade(&mut c,Some(0));let slot=c.deck.slots.iter().position(|s|s.card==deck::Card::Magnet).unwrap();c.deck.slots[slot+1]=deck::Slot{card:deck::Card::Repeater,rank:1,cd:0};assert!(c.deck.spec(slot+1).is_some_and(|s|matches!(s.effect,deck::Effect::Kinetic|deck::Effect::Explosive)));}
#[test]fn gear_offer_is_real_equipment(){let mut w=world();w.cars[0].xp=3;w.cars[0].upgrades=2;w.step([Input::default();10]);assert_eq!(w.cars[0].choices.len(),3);assert!(w.cars[0].choices.iter().all(|u|matches!(u,Upgrade::EquipScatter|Upgrade::EquipRepeater|Upgrade::EquipFlak|Upgrade::EquipRocket|Upgrade::EquipRail|Upgrade::EquipMortar|Upgrade::EquipPulseRing|Upgrade::EquipSpiral|Upgrade::EquipSeekerSwarm)));let mut a=[Input::default();10];a[0].choice=Some(1);w.step(a);assert!(w.cars[0].deck.slots.iter().any(|s|matches!(s.card,deck::Card::Scatter|deck::Card::Repeater|deck::Card::Flak|deck::Card::Rocket|deck::Card::Rail|deck::Card::Mortar|deck::Card::Pulse|deck::Card::Spiral|deck::Card::SeekerSwarm)));assert_eq!(w.cars[0].upgrades,3);}
#[test]fn enemy_collision_can_knock_car_back_in(){let mut w=world();w.cars[0].p=V::new(SAFE+3.12,0.);w.cars[5].p=V::new(SAFE+0.12,0.);w.cars[0].v=V::new(-12.,0.);w.resolve();for _ in 0..30{w.step([Input::default();10]);}assert!(!w.cars[5].outside);assert!(w.cars[0].knocks_in>0);}
#[test]fn ally_tow_never_falls_back_to_enemy(){let mut w=world();w.cars[0].p=V::new(34.,0.);w.cars[5].p=V::new(37.,0.);for i in 1..5{w.cars[i].p=V::new(-15.,i as f32*4.);}let mut a=[Input::default();10];a[0].tow=true;w.step(a);assert_eq!(w.cars[0].cd[3],0);assert_eq!(w.rescues,0);}
#[test]fn armor_reduces_damage_and_anchor_increases_mass(){let mut w=world();let original=w.cars[0].mass();w.cars[0].armor=Armor::Anchor;assert!(w.cars[0].mass()>original);assert!(Armor::Composite.damage()<Armor::Reactive.damage());assert!(Armor::Reactive.damage()<Armor::Stock.damage());}
#[test]fn time_limit_never_awards_partial_escape_win(){let mut w=world();w.tick=MATCH_LIMIT;for i in 0..4{w.cars[i].p=V::new(SAFE+1.,0.);}w.resolve();assert_eq!(w.result,Some(Result::Draw));}
#[test]fn explicit_invalid_target_never_falls_back(){let mut w=world();w.cars[0].p=V::new(34.,0.);w.cars[1].p=V::new(32.,0.);let mut a=[Input::default();10];a[0].tow=true;a[0].target=Some(5);w.step(a);assert_eq!(w.cars[0].cd[3],0);}
#[test]fn smoke_blocks_hostile_lock_not_contact(){let mut w=world();w.cars[0].p=V::new(34.,0.);w.cars[5].p=V::new(38.,0.);w.cars[5].smoke_ticks=60;let mut a=[Input::default();10];a[0].tow_enemy=true;a[0].target=Some(5);w.step(a);assert_eq!(w.cars[0].cd[3],0);}
#[test]fn grip_and_team_supply_consume_only_once(){let mut w=world();let mut a=[Input::default();10];a[0].extra[0]=true;w.step(a);assert_eq!(w.cars[0].supplies[0],0);assert!(w.cars[0].grip_ticks>0);w.cars[0].item_cd=0;w.cars[1].p=w.cars[0].p+V::new(4.,0.);w.cars[1].energy=0.;a[0].extra=[false,false,true,false];a[0].target=Some(1);w.step(a);assert_eq!(w.cars[0].supplies[2],0);assert!(w.cars[1].energy>=30.);}
#[test]fn repulsor_hits_enemy_in_cone_not_ally(){let mut w=world();for i in 0..10{w.cars[i].p=V::new(-20.,(i as f32-5.)*4.);}w.cars[0].p=V::new(5.,0.);w.cars[0].heading=V::new(1.,0.);w.cars[0].weapon=Weapon::Pulse;w.cars[5].p=V::new(10.,0.);w.cars[1].p=V::new(9.,4.);let mut a=[Input::default();10];a[0].ram=true;w.step(a);assert!(w.weapon_hits>0);assert!(w.cars[5].v.x>0.);assert!(w.cars[1].v.x.abs()<0.1);}
#[test]fn downhill_gravity(){let mut w=world();w.cars[0].p=V::new(25.,0.);w.step([Input::default();10]);assert!(w.cars[0].v.x<0.);}
#[test]fn deterministic_finite(){let mut a=world();let mut b=world();for _ in 0..1800{a.bot_step();b.bot_step();}assert_eq!(a.counts(),b.counts());for (x,y) in a.cars.iter().zip(&b.cars){assert_eq!(x.p,y.p);assert!(x.p.x.is_finite()&&x.p.z.is_finite());}}
#[test]fn drafting_requires_a_same_team_leader_ahead_and_matching_velocity(){
 let mut w=world();for i in 2..10{w.cars[i].p=V::new(-40.,i as f32*8.);}
 w.cars[0].p=V::new(0.,0.);w.cars[0].heading=V::new(1.,0.);w.cars[0].v=V::new(8.,0.);
 w.cars[1].p=V::new(5.,0.);w.cars[1].heading=V::new(1.,0.);w.cars[1].v=V::new(8.,0.);
 let mask=w.drafting_mask();assert!(mask[0]);assert!(!mask[1]);
 w.cars[1].team=1;assert!(!w.drafting_mask()[0]);
}
#[test]fn drafting_builds_a_team_convoy_without_a_combat_buff(){
 let mut w=world();for i in 2..10{w.cars[i].p=V::new(-40.,i as f32*8.);}
 w.cars[0].p=V::new(0.,0.);w.cars[0].heading=V::new(1.,0.);w.cars[0].v=V::new(8.,0.);
 w.cars[1].p=V::new(5.,0.);w.cars[1].heading=V::new(1.,0.);w.cars[1].v=V::new(8.,0.);
 w.step([Input::default();10]);assert!(w.cars[0].drafting);assert_eq!(w.cars[0].draft_ticks,1);assert!(!w.cars[1].drafting);
}
#[test]fn drift_charge_rewards_controlled_lateral_slip_not_straight_speed(){
 let mut w=world();for i in 1..10{w.cars[i].p=V::new(-40.,i as f32*8.);}
 w.cars[0].p=V::default();w.cars[0].heading=V::new(1.,0.);w.cars[0].v=V::new(7.,5.);
 w.step([Input::default();10]);assert!(w.cars[0].drift_charge>0.0);
 let mut straight=world();for i in 1..10{straight.cars[i].p=V::new(-40.,i as f32*8.);}
 straight.cars[0].p=V::default();straight.cars[0].heading=V::new(1.,0.);straight.cars[0].v=V::new(8.,0.);
 straight.step([Input::default();10]);assert_eq!(straight.cars[0].drift_charge,0.0);
}
#[test]fn controlled_reverse_slip_can_charge_but_outside_drift_is_disabled(){
 let mut reverse=world();for i in 1..10{reverse.cars[i].p=V::new(-40.,i as f32*8.);}reverse.cars[0].p=V::default();reverse.cars[0].heading=V::new(1.,0.);reverse.cars[0].v=V::new(-7.,5.);reverse.step([Input::default();10]);assert!(reverse.cars[0].drift_charge>0.0);
 let mut outside=world();for i in 1..10{outside.cars[i].p=V::new(-40.,i as f32*8.);}outside.cars[0].p=V::new(SAFE+1.,0.);outside.cars[0].outside=true;outside.cars[0].heading=V::new(1.,0.);outside.cars[0].v=V::new(7.,5.);outside.step([Input::default();10]);assert_eq!(outside.cars[0].drift_charge,0.);
}
#[test]fn perfect_drift_slingshot_consumes_charge_and_rewards_timing(){
 let mut charged=world();let mut plain=world();
 for w in [&mut charged,&mut plain]{for i in 1..10{w.cars[i].p=V::new(-40.,i as f32*8.);}w.cars[0].p=V::default();w.cars[0].heading=V::new(1.,0.);w.cars[0].energy=100.;}
 charged.cars[0].drift_charge=1.0;
 let mut input=[Input::default();10];input[0].boost=true;
 charged.step(input);plain.step(input);
 assert_eq!(charged.cars[0].perfect_drifts,1);assert_eq!(charged.cars[0].drift_charge,0.);
 assert_eq!(charged.cars[0].cd[0],375);assert_eq!(plain.cars[0].cd[0],420);
 assert!(charged.cars[0].v.x>plain.cars[0].v.x+1.4);
 assert!(charged.cars[0].energy>plain.cars[0].energy+3.9);
 assert!(charged.cars[0].perfect_drift_until>charged.tick);
}
#[test]fn bot_releases_a_ready_drift_when_radial_alignment_is_safe(){
 let mut w=world();w.tick=60*60;let c=&mut w.cars[0];c.p=V::new(25.,0.);c.v=V::new(1.8,0.);c.heading=V::new(1.,0.);c.drift_charge=0.9;c.energy=80.;c.cd[0]=0;
 assert!(w.bot(0).boost);
}
#[test]fn mvp_ties_use_canonical_seat_not_the_local_view_order(){let mut w=world();w.cars[0].perfect_drifts=1;w.cars[5].perfect_drifts=1;assert_eq!(w.mvp(),Some(0));w.cars.swap(0,5);let expected=w.cars.iter().position(|c|c.seat_id==0).unwrap();assert_eq!(w.mvp(),Some(expected));}
#[test]fn tactical_hint_prioritizes_objective_and_is_read_only(){
 let mut w=world();for i in 5..9{w.cars[i].outside=true;}let before=serde_json::to_string(&w).unwrap();
 assert_eq!(w.tactical_hint(0),"DENY FINAL ESCAPE");assert_eq!(serde_json::to_string(&w).unwrap(),before);
 w.cars[0].hp=20.;assert_eq!(w.tactical_hint(0),"REQUEST RESCUE");
 let mut duel=World::new_duel(1,Role::Phantom);duel.cars[0].drift_charge=0.9;assert_eq!(duel.tactical_hint(0),"ALIGN / BOOST");
}
#[test]fn mvp_is_absent_when_no_contribution_is_recorded(){assert_eq!(world().mvp(),None);}
#[test]fn contribution_score_and_mvp_reward_real_teamplay(){
 let mut w=world();w.cars[2].pushes_out=2;w.cars[2].knocks_in=1;w.cars[2].assists=1;w.cars[2].perfect_drifts=2;w.cars[2].deck.linked=1;
 w.cars[7].deck.shots=20;assert!(w.contribution_score(2)>w.contribution_score(7));assert_eq!(w.mvp(),Some(2));
}
#[test]fn old_serialized_worlds_default_new_drift_and_draft_fields(){
 let mut value=serde_json::to_value(world()).unwrap();
 for car in value["cars"].as_array_mut().unwrap(){let object=car.as_object_mut().unwrap();object.remove("drafting");object.remove("draft_ticks");object.remove("drift_charge");object.remove("perfect_drifts");object.remove("perfect_drift_until");object.remove("seat_id");}
 let restored:World=serde_json::from_value(value).unwrap();assert!(restored.cars.iter().all(|c|!c.drafting&&c.draft_ticks==0&&c.drift_charge==0.&&c.perfect_drifts==0&&c.perfect_drift_until==0&&c.seat_id==0));
}


 #[test]fn new_bullet_hell_weapons_are_selectable_and_install_into_the_deck(){for (upgrade,card) in [(Upgrade::EquipPulseRing,deck::Card::Pulse),(Upgrade::EquipSpiral,deck::Card::Spiral),(Upgrade::EquipSeekerSwarm,deck::Card::SeekerSwarm)]{let mut w=World::new(13,Role::Ares);let racer=&mut w.cars[0];racer.choices=vec![upgrade];World::apply_upgrade(racer,Some(0));assert!(racer.deck.slots.iter().any(|slot|slot.card==card));assert!(!upgrade.name().is_empty());assert!(!upgrade.detail().is_empty());}}
}
