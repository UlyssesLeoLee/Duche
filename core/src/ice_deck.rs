//! Ordered weapon modules with deterministic travel-time projectiles and counterplay.
use serde::{Serialize,Deserialize};
use super::{V,World,tangent_impulse};
pub const SLOTS:usize=6;
pub const MAX_PROJECTILES:usize=128;

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Card{#[default]Empty,Cannon,Scatter,Rail,Magnet,Primer,Relay,Plating,Repair,Nitro,Rescue,Repeater,Flak,Rocket,Mortar,Harpoon,Mine,Emp,Drone,Pulse,Spiral,SeekerSwarm}
impl Card{
 pub fn name(self)->&'static str{match self{Self::Empty=>"EMPTY",Self::Cannon=>"AUTO CANNON",Self::Scatter=>"SCATTERGUN",Self::Rail=>"RAIL LANCE",Self::Magnet=>"MAGNET",Self::Primer=>"PRIMER",Self::Relay=>"RANGE RELAY",Self::Plating=>"PLATING",Self::Repair=>"REPAIR BEAM",Self::Nitro=>"NITRO",Self::Rescue=>"RESCUE BEAM",Self::Repeater=>"REPEATER",Self::Flak=>"FLAK BURST",Self::Rocket=>"SEEKER ROCKET",Self::Mortar=>"MORTAR",Self::Harpoon=>"HARPOON",Self::Mine=>"MINE LAYER",Self::Emp=>"EMP PULSE",Self::Drone=>"HUNTER DRONE",Self::Pulse=>"PULSE RING",Self::Spiral=>"SPIRAL SUPPRESSOR",Self::SeekerSwarm=>"SEEKER SWARM"}}
 pub fn icon(self)->usize{match self{Self::Empty=>0,Self::Cannon=>6,Self::Scatter=>7,Self::Rail=>8,Self::Magnet=>2,Self::Primer=>16,Self::Relay=>4,Self::Plating=>13,Self::Repair=>13,Self::Nitro=>4,Self::Rescue=>2,Self::Repeater=>7,Self::Flak=>8,Self::Rocket=>6,Self::Mortar=>8,Self::Harpoon=>2,Self::Mine=>13,Self::Emp=>16,Self::Drone=>6,Self::Pulse=>16,Self::Spiral=>8,Self::SeekerSwarm=>6}}
 fn spec(self)->Option<Spec>{
  use Effect::*;use Flight::*;
  let s=match self{
   Self::Cannon=>Spec::new(5.,24.,15.,150,3.0,0.45,34.,0.55,0.88,0.,0,70,1,Bolt,Kinetic),
   Self::Scatter=>Spec::new(0.8,9.,5.,96,4.4,1.15,32.,0.65,0.72,0.,0,35,5,Bolt,Kinetic),
   Self::Rail=>Spec::new(14.,38.,29.,270,7.5,1.6,76.,0.0,0.997,0.,24,64,1,Rail,Kinetic),
   Self::Magnet=>Spec::new(7.,22.,14.,210,0.,-1.1,30.,0.,0.86,0.,0,58,1,Bolt,Pull),
   Self::Rescue=>Spec::new(0.,18.,10.,300,0.,-1.5,30.,0.,0.78,0.,0,48,1,Beam,Rescue),
   Self::Repeater=>Spec::new(4.,26.,14.,36,1.05,0.18,48.,0.,0.97,0.,0,38,1,Bolt,Kinetic),
   Self::Flak=>Spec::new(8.,25.,17.,210,4.5,1.4,24.,3.2,0.95,0.,0,70,1,Bolt,Explosive),
   Self::Rocket=>Spec::new(12.,34.,22.,240,6.0,1.8,12.,2.8,0.88,0.035,0,210,1,Guided,Explosive),
   Self::Mortar=>Spec::new(18.,44.,30.,300,8.0,2.2,26.,4.4,0.94,0.,0,120,1,Mortar,Explosive),
   Self::Harpoon=>Spec::new(6.,22.,15.,240,1.5,-2.2,26.,0.,0.92,0.,0,65,1,Bolt,Pull),
   Self::Mine=>Spec::new(0.,14.,8.,240,6.0,2.5,0.,3.8,0.80,0.,45,600,1,Mine,Explosive),
   Self::Emp=>Spec::new(5.,20.,13.,240,1.0,0.9,28.,3.5,0.93,0.,0,70,1,Bolt,Emp),
   Self::Drone=>Spec::new(10.,30.,21.,300,4.0,1.0,8.,1.4,0.90,0.075,0,240,1,Drone,Explosive),
   Self::Repair=>Spec::new(0.,18.,10.,180,8.0,0.,0.,0.,0.82,0.,0,1,1,Beam,Repair),
   // Full-circle low-damage shots create explicit safe lanes between projectiles.
   Self::Pulse=>Spec::new(12.,36.,24.,240,18.,0.9,28.,0.,-1.0,0.,24,90,12,Bolt,Kinetic),
   // Spiral projectiles curve at a fixed angular rate; they never snap to the target.
   Self::Spiral=>Spec::new(14.,38.,26.,270,18.,1.0,18.,0.,-1.0,0.045,20,150,2,Spiral,Kinetic),
   // Three guided missiles have a strict turn-rate cap and a readable launch windup.
   Self::SeekerSwarm=>Spec::new(20.,50.,34.,300,24.,1.4,14.,2.2,0.72,0.035,30,210,3,Guided,Explosive),
   _=>return None,
  };
  Some(s)
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Flight{Bolt,Rail,Guided,Mortar,Mine,Drone,Beam,Spiral}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Effect{Kinetic,Explosive,Pull,Emp,Repair,Rescue}
#[derive(Clone,Copy,Debug)]
pub struct Spec{
 pub min_range:f32,pub max_range:f32,pub optimal_range:f32,pub cooldown:u32,
 pub damage:f32,pub impulse:f32,pub speed:f32,pub splash:f32,pub cone:f32,
 pub turn_rate:f32,pub windup:u16,pub ttl:u16,pub pellets:u8,pub flight:Flight,pub effect:Effect,
}
impl Spec{const fn new(min_range:f32,max_range:f32,optimal_range:f32,cooldown:u32,damage:f32,impulse:f32,speed:f32,splash:f32,cone:f32,turn_rate:f32,windup:u16,ttl:u16,pellets:u8,flight:Flight,effect:Effect)->Self{Self{min_range,max_range,optimal_range,cooldown,damage,impulse,speed,splash,cone,turn_rate,windup,ttl,pellets,flight,effect}}}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
pub struct Projectile{
 pub owner:u8,pub team:u8,pub slot:u8,pub card:Card,pub flight:Flight,pub effect:Effect,pub turn_rate:f32,
 pub p:V,pub origin:V,pub velocity:V,pub target:Option<u8>,pub destination:V,pub max_range:f32,
 pub age:u16,pub ttl:u16,pub warmup:u16,pub arming:u16,pub splash:f32,
 pub damage:f32,pub impulse:f32,pub pierce:u8,pub last_hit:Option<u8>,pub travelled:f32,
}
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize)]
pub struct Slot{pub card:Card,pub rank:u8,pub cd:u32}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Deck{pub slots:[Slot;SLOTS],pub aim:V,pub edit_cd:u32,pub shots:u32,pub last_target:Option<usize>,pub last_shot:u32,#[serde(default)]pub points:u8,#[serde(default)]pub forged:u32,#[serde(default)]pub fused:u32,#[serde(default)]pub linked:u32,#[serde(default)]pub supported:u32,#[serde(default)]pub mark:Option<(usize,usize,u32)>}
impl Default for Deck{fn default()->Self{let mut slots=[Slot::default();SLOTS];slots[0]=Slot{card:Card::Primer,rank:1,cd:0};slots[1]=Slot{card:Card::Cannon,rank:1,cd:180};Self{slots,aim:V::default(),edit_cd:0,shots:0,last_target:None,last_shot:0,points:0,forged:0,fused:0,linked:0,supported:0,mark:None}}}
impl Deck{
 pub fn acquire(&mut self,card:Card){if card==Card::Empty{return;}if let Some(s)=self.slots.iter_mut().find(|s|s.card==Card::Empty){*s=Slot{card,rank:1,cd:120};}else if let Some(s)=self.slots.iter_mut().find(|s|s.card==card&&s.rank<3){s.rank+=1;}else{self.grant();}}
 pub fn swap(&mut self,a:usize,b:usize){if a<SLOTS&&b<SLOTS&&a!=b&&self.edit_cd==0{self.slots.swap(a,b);self.edit_cd=90;self.mark=None;}}
 pub fn grant(&mut self){self.points=self.points.saturating_add(1).min(12);}
 pub fn upgrade(&mut self,i:usize)->bool{if self.edit_cd>0||i>=SLOTS||self.slots[i].card==Card::Empty||self.slots[i].rank>=3||self.points<self.slots[i].rank.max(1){return false;}let cost=self.slots[i].rank.max(1);self.points-=cost;self.slots[i].rank+=1;self.forged+=1;self.edit_cd=90;true}
 pub fn fusion_partner(&self,i:usize)->Option<usize>{let s=self.slots.get(i)?;if s.card==Card::Empty||s.rank>=3{return None;}(0..SLOTS).find(|&j|j!=i&&self.slots[j].card==s.card&&self.slots[j].rank==s.rank)}
 pub fn fuse(&mut self,i:usize)->bool{if self.edit_cd>0{return false;}let Some(j)=self.fusion_partner(i)else{return false;};self.slots[i].rank+=1;self.slots[i].cd=self.slots[i].cd.max(self.slots[j].cd);self.slots[j]=Slot::default();self.fused+=1;self.edit_cd=90;self.mark=None;true}
 pub fn spec(&self,i:usize)->Option<Spec>{
  let slot=*self.slots.get(i)?;let mut s=slot.card.spec()?;let rank=1.+0.25*slot.rank.saturating_sub(1)as f32;
  let prev=i.checked_sub(1).map(|j|self.slots[j]).unwrap_or_default();let next=self.slots.get(i+1).copied().unwrap_or_default();
  if prev.card==Card::Relay{s.max_range*=1.25+0.05*prev.rank as f32;}
  if next.card==Card::Relay{s.cooldown=((s.cooldown as f32*(0.80-0.05*next.rank as f32)).round()as u32).max(60);}
  if prev.card==Card::Primer{s.damage*=1.35+0.10*prev.rank as f32;}
  // Ordered support chains create distinct rescue and sustain builds.
  if prev.card==Card::Repair&&slot.card==Card::Rescue{s.max_range*=1.20;s.impulse*=1.25;}
  if prev.card==Card::Rescue&&slot.card==Card::Repair{s.damage*=1.25;}
  s.damage*=rank;s.impulse*=rank;
  Some(s)
 }
 // Backwards-compatible compact profile used by the HUD and build scoring.
 pub fn profile(&self,i:usize)->Option<(f32,u32,f32,f32)>{let s=self.spec(i)?;Some((s.max_range,s.cooldown,s.damage,s.impulse))}
 pub fn preferred_range(&self)->Option<f32>{let mut weighted=0.;let mut total=0.;for i in 0..SLOTS{if let Some(s)=self.spec(i){let weight=match s.effect{Effect::Kinetic|Effect::Explosive=>(s.damage*60./s.cooldown.max(1)as f32).sqrt().clamp(0.15,2.5),Effect::Pull=>0.35,Effect::Emp=>0.25,Effect::Repair|Effect::Rescue=>0.};weighted+=s.optimal_range*weight;total+=weight;}}(total>0.).then_some(weighted/total)}
 pub fn active_synergies(&self)->Vec<&'static str>{
  let mut active=Vec::new();
  for i in 1..SLOTS{let prev=self.slots[i-1].card;let card=self.slots[i].card;
   let amplified=self.spec(i).is_some_and(|s|s.damage>0.0);let offensive=self.spec(i).is_some_and(|s|matches!(s.effect,Effect::Kinetic|Effect::Explosive));
   if prev==Card::Primer&&amplified{active.push("primer_amplifier");}
   if prev==Card::Relay&&self.spec(i).is_some(){active.push("range_relay");}
   if card==Card::Relay&&self.spec(i-1).is_some(){active.push("relay_cadence");}
   if offensive{match prev{Card::Magnet=>active.push("magnet_followup"),Card::Harpoon=>active.push("harpoon_followup"),Card::Emp=>active.push("emp_followup"),_=>{}}}
   if prev==Card::Repair&&card==Card::Rescue{active.push("rescue_extraction");}
   if prev==Card::Rescue&&card==Card::Repair{active.push("field_medic");}
  }
  active
 }
 pub fn slot_linked(&self,i:usize)->bool{
  if i>=SLOTS||self.slots[i].card==Card::Empty{return false;}
  let pair_linked=|a:usize,b:usize|{
   let left=self.slots[a].card;let right=self.slots[b].card;
   let right_spec=self.spec(b);let left_spec=self.spec(a);
   (left==Card::Primer&&right_spec.is_some_and(|s|s.damage>0.0))
    ||(left==Card::Relay&&right_spec.is_some())
    ||(right==Card::Relay&&left_spec.is_some())
    ||(matches!(left,Card::Magnet|Card::Harpoon|Card::Emp)&&right_spec.is_some_and(|s|matches!(s.effect,Effect::Kinetic|Effect::Explosive)))
    ||(left==Card::Repair&&right==Card::Rescue)
    ||(left==Card::Rescue&&right==Card::Repair)
  };
  (i>0&&pair_linked(i-1,i))||(i+1<SLOTS&&pair_linked(i,i+1))
 }
 fn score(&self,role:super::Role)->f32{let mut value=0.;for i in 0..SLOTS{if let Some(s)=self.spec(i){let weight=if s.effect==Effect::Repair||s.effect==Effect::Rescue{if role==super::Role::Hephaestus{1.8}else{0.75}}else{1.};let previous=i.checked_sub(1).map(|j|self.slots[j].card).unwrap_or(Card::Empty);let combo=if matches!(previous,Card::Magnet|Card::Harpoon|Card::Emp)&&matches!(s.effect,Effect::Kinetic|Effect::Explosive){0.22}else if previous==Card::Repair&&self.slots[i].card==Card::Rescue{0.24}else if previous==Card::Rescue&&self.slots[i].card==Card::Repair{0.20}else{0.};value+=weight*(s.max_range*0.025+(s.damage*0.25+s.impulse.abs()*1.6)*60./s.cooldown.max(1)as f32+combo);}}value}
 pub fn bot_edit(&self,role:super::Role)->(Option<[usize;2]>,Option<usize>,Option<usize>){if self.edit_cd>0{return(None,None,None);}let mut best=self.score(role);let mut swap=None;for i in 0..SLOTS{for j in i+1..SLOTS{let mut trial=self.clone();trial.slots.swap(i,j);let score=trial.score(role);if score>best+0.015{best=score;swap=Some([i,j]);}}}if swap.is_some(){return(swap,None,None);}if let Some(i)=(0..SLOTS).find(|&i|self.fusion_partner(i).is_some()&&self.slots.iter().filter(|s|s.card!=Card::Empty).count()>=5){return(None,None,Some(i));}let mut forge=None;let mut best_gain=0.;for i in 0..SLOTS{let slot=self.slots[i];if slot.card==Card::Empty||slot.rank>=3||self.points<slot.rank.max(1){continue;}let mut trial=self.clone();trial.slots[i].rank+=1;let gain=(trial.score(role)-self.score(role))/slot.rank.max(1)as f32;if gain>best_gain{best_gain=gain;forge=Some(i);}}(None,forge,None)}
}
fn aim_step(current:V,target:V)->V{let from=if current.len()<0.1{target}else{current};let a=from.z.atan2(from.x);let b=target.z.atan2(target.x);let d=(b-a+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI;let a=a+d.clamp(-0.10,0.10);V::new(a.cos(),a.sin())}
fn rotate(v:V,angle:f32)->V{let(c,s)=(angle.cos(),angle.sin());V::new(v.x*c-v.z*s,v.x*s+v.z*c)}
fn distance(a:V,b:V)->f32{(a-b).len()}
fn target_for(w:&World,i:usize,slot_index:usize,s:Spec,aim:V)->Option<(usize,f32)>{
 let c=&w.cars[i];(0..w.cars.len()).filter_map(|j|{
  if j==i||w.duel&&j%5!=0{return None;}let t=&w.cars[j];let support=matches!(s.effect,Effect::Repair|Effect::Rescue);
  if (t.team==c.team)!=support||t.outside&&support||t.smoke_ticks>0&&s.flight==Flight::Guided{return None;}
  if support&&s.effect==Effect::Repair&&(t.hp>=94.||t.jam_ticks>0){return None;}
  if support&&s.effect==Effect::Rescue&&(c.p.len()<=t.p.len()+2.||(c.p-t.p).dot(t.p.unit())<=0.5){return None;}
  if support&&s.effect==Effect::Rescue&&!w.needs_help(j){return None;}
  let delta=t.p-c.p;let d=delta.len();if d<s.min_range||d>s.max_range||d<0.1||delta.unit().dot(aim)<s.cone{return None;}
  Some((j,d))
 }).max_by(|(j,dj),(k,dk)|{
  let score=|j:usize,d:f32|{let t=&w.cars[j];if !matches!(s.effect,Effect::Repair|Effect::Rescue)&&w.cars[i].deck.mark.is_some_and(|(slot,target,until)|slot==slot_index&&target==j&&w.tick<=until){1_000.+(100.-t.hp)*0.01-d*0.001}else if s.effect==Effect::Repair||s.effect==Effect::Rescue{(100.-t.hp)*0.04+if t.stun>0{2.}else{0.}-d*0.03}else{(if t.outside{1.8}else{0.})+(100.-t.hp)*0.006-(d-s.optimal_range).abs()*0.035+if t.shield>0{-0.3}else{0.}}};
  score(*j,*dj).total_cmp(&score(*k,*dk))
 })
}
fn projectile(w:&World,i:usize,k:usize,target:Option<usize>,spec:Spec)->Projectile{
 let c=&w.cars[i];let aim=if c.deck.aim.len()>0.1{c.deck.aim}else{c.heading};let d=target.map(|j|distance(c.p,w.cars[j].p)).unwrap_or(spec.optimal_range);
 let destination=target.map(|j|{let t=&w.cars[j];if spec.flight==Flight::Mortar{t.p+t.v*(d/spec.speed.max(1.)*0.42)}else{t.p}}).unwrap_or(c.p+aim*spec.optimal_range.min(10.));
 let flight_ticks=if spec.flight==Flight::Mortar{(((destination-c.p).len()/spec.speed.max(1.)*60.).ceil()as u16).clamp(12,150)}else{spec.ttl};
 let mut velocity=aim*spec.speed;
 if spec.flight==Flight::Mortar{velocity=(destination-c.p)*(60./flight_ticks.max(1)as f32);}
 let p=if spec.flight==Flight::Mine{c.p+aim*destination_distance(c.p,destination).min(8.)}else{c.p};
 Projectile{owner:i as u8,team:c.team as u8,slot:k as u8,card:c.deck.slots[k].card,flight:spec.flight,effect:spec.effect,turn_rate:spec.turn_rate,p,origin:c.p,velocity,target:target.map(|j|j as u8),destination,max_range:spec.max_range,age:0,ttl:if spec.flight==Flight::Mortar{flight_ticks}else{spec.ttl},warmup:spec.windup,arming:if spec.flight==Flight::Mine{45}else{0},splash:spec.splash,damage:spec.damage,impulse:spec.impulse,pierce:if spec.flight==Flight::Rail{1}else{0},last_hit:None,travelled:0.}
}
fn destination_distance(a:V,b:V)->f32{(b-a).len()}
fn radial_touch(w:&mut World,owner:usize,target:usize,impulse:V,support:bool){let radial=impulse.dot(w.cars[target].p.unit());if support&&radial>0.3{w.cars[target].ally_touch=Some((owner,w.tick));w.cars[target].enemy_touch=None;}else if !support&&radial< -0.3{w.cars[target].enemy_touch=Some((owner,w.tick));w.cars[target].ally_touch=None;}}
fn impact(w:&mut World,p:Projectile,center:V,direct:Option<usize>){
 let support=matches!(p.effect,Effect::Repair|Effect::Rescue);let owner=p.owner as usize;
 let targets:Vec<usize>=if let Some(hit)=direct{if p.splash>0.{(0..w.cars.len()).filter(|&j|j!=owner&&w.cars[j].team!=p.team as usize&&(!w.duel||j%5==0)&&(j==hit||(w.cars[j].p-center).len()<=p.splash)).collect()}else{vec![hit]}}else{(0..w.cars.len()).filter(|&j|j!=owner&&w.cars[j].team!=p.team as usize&&(!w.duel||j%5==0)&&(w.cars[j].p-center).len()<=p.splash.max(0.1)).collect()};
 for j in targets{if j>=w.cars.len()||j==owner{continue;}if support!=(w.cars[j].team==p.team as usize){continue;}let delta=w.cars[j].p-center;let d=delta.len();let is_direct=direct==Some(j);if !is_direct&&p.splash>0.&&d>p.splash{continue;}let fall=if is_direct||p.splash<=0.{1.}else{(1.-d/p.splash*0.65).clamp(0.25,1.)};
  if p.effect==Effect::Repair{let c=&mut w.cars[j];let healed=(p.damage*fall).min(100.-c.hp);c.hp=(c.hp+p.damage*fall).min(100.);c.energy=(c.energy+3.*fall).min(c.capacity());if healed>0.1{w.cars[owner].assists+=1;w.cars[owner].deck.supported+=1;}continue;}
  let chain=matches!(p.effect,Effect::Kinetic|Effect::Explosive)&&w.cars[owner].deck.mark.is_some_and(|(slot,target,until)|slot==p.slot as usize&&target==j&&w.tick<=until);
  let origin_direction=if matches!(p.effect,Effect::Pull|Effect::Rescue){(w.cars[j].p-w.cars[owner].p).unit()}else if d>0.01{delta.unit()}else{p.velocity.unit()};
  let t=&mut w.cars[j];let guard=1.-t.deck.slots.iter().filter(|s|s.card==Card::Plating).map(|s|0.15+0.05*s.rank as f32).fold(0.0_f32,f32::max);let shield=if t.shield>0&&!support{0.35}else{1.};
  if !support{let range=(p.p-p.origin).len().max((p.destination-p.origin).len());let falloff=match p.card{Card::Cannon=>if range>15.{(1.-(range-15.)/30.).clamp(0.60,1.)}else{1.},Card::Repeater=>if range>14.{(1.-(range-14.)/24.).clamp(0.50,1.)}else{1.},Card::Flak=>if range>17.{(1.-(range-17.)/24.).clamp(0.65,1.)}else{1.},_=>1.};t.hp=(t.hp-p.damage*fall*falloff*guard*shield*t.armor.damage()*if chain{1.10}else{1.}).max(0.);t.last_hit=w.tick;}
  let impulse=tangent_impulse(t.p,origin_direction,p.impulse*fall*shield/t.mass()*if chain{1.25}else{1.});t.v=t.v+impulse;
  if p.effect==Effect::Emp{t.energy=(t.energy-18.*fall).max(0.);t.drift_charge=(t.drift_charge-0.45*fall).max(0.);t.jam_ticks=t.jam_ticks.max(90);t.cd[0]=t.cd[0].max(36);}
  radial_touch(w,owner,j,impulse,support);
  if chain{w.cars[owner].deck.mark=None;w.cars[owner].deck.linked+=1;}
  if matches!(p.card,Card::Magnet|Card::Harpoon|Card::Emp){let next=p.slot as usize+1;if next<SLOTS{if let Some(next_spec)=w.cars[owner].deck.spec(next).filter(|s|matches!(s.effect,Effect::Kinetic|Effect::Explosive)){let ready=w.cars[owner].deck.slots[next].cd.max(next_spec.cooldown);w.cars[owner].deck.mark=Some((next,j,w.tick+ready+180));}}}
  if support{w.cars[owner].assists+=1;w.cars[owner].deck.supported+=1;w.rescues+=1;}else{w.weapon_hits+=1;}
 }
}
fn advance(w:&mut World){
 let mut active=Vec::with_capacity(w.projectiles.len());let shots=std::mem::take(&mut w.projectiles);
 for mut p in shots{
  p.age=p.age.saturating_add(1);if p.age>=p.ttl{if p.flight==Flight::Mine{continue;}if p.flight==Flight::Mortar{impact(w,p,p.destination,None);}continue;}
  if p.flight==Flight::Mine{if p.age>=p.arming{let trigger=(0..w.cars.len()).filter(|&j|w.cars[j].team!=p.team as usize&&(!w.duel||j%5==0)).find(|&j|distance(w.cars[j].p,p.p)<3.8);if trigger.is_some(){impact(w,p,p.p,None);continue;}}active.push(p);continue;}
  if p.warmup>0{p.warmup-=1;active.push(p);continue;}
  if p.flight==Flight::Spiral{p.velocity=rotate(p.velocity,p.turn_rate);}
  if p.flight==Flight::Guided||p.flight==Flight::Drone{if let Some(j)=p.target.map(|x|x as usize).filter(|&j|j<w.cars.len()&&w.cars[j].team!=p.team as usize&&w.cars[j].smoke_ticks==0){let desired=(w.cars[j].p-p.p).unit();let current=p.velocity.unit();let a=current.z.atan2(current.x);let b=desired.z.atan2(desired.x);let delta=(b-a+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI;let angle=a+delta.clamp(-p.turn_rate,p.turn_rate);p.velocity=V::new(angle.cos(),angle.sin())*p.velocity.len();}else{p.target=None;}}
  let old=p.p;p.p=p.p+p.velocity*(1./60.);p.travelled+=(p.p-old).len();if p.flight!=Flight::Mortar&&p.flight!=Flight::Mine&&p.travelled>p.max_range{continue;}
  let collision=(0..w.cars.len()).filter(|&j|j!=p.owner as usize&&w.cars[j].team!=p.team as usize&&(!w.duel||j%5==0)&&Some(j)!=p.last_hit.map(|x|x as usize)).find(|&j|distance(w.cars[j].p,p.p)<1.55);
  if let Some(j)=collision{impact(w,p,p.p,Some(j));if p.pierce>0{p.pierce-=1;p.last_hit=Some(j as u8);active.push(p);}}
  else if p.flight==Flight::Mortar&&distance(p.p,p.destination)<0.8{impact(w,p,p.destination,None);}
  else if p.travelled>48.||p.p.len()>super::LIMIT+5.{if p.flight==Flight::Mortar{impact(w,p,p.destination,None);}}
  else{active.push(p);}
 }
 w.projectiles=active;
}
pub(super) fn step(w:&mut World,inputs:&[super::Input;10]){
 for i in 0..10{let a=inputs[i];let c=&mut w.cars[i];let d=&mut c.deck;if d.mark.is_some_and(|(_,_,until)|w.tick>until){d.mark=None;}d.edit_cd=d.edit_cd.saturating_sub(1);if let Some(i)=a.fuse{d.fuse(i);}else if let Some(i)=a.forge{d.upgrade(i);}else if let Some([x,y])=a.swap{d.swap(x,y);}for s in &mut d.slots{s.cd=s.cd.saturating_sub(1);}let aim=a.aim.filter(|v|v.x.is_finite()&&v.z.is_finite()&&v.len()>0.1).unwrap_or_else(||if d.aim.len()>0.1{d.aim}else{c.heading});d.aim=aim_step(d.aim,aim);}
 advance(w);
 let mut launches=Vec::new();
 for i in 0..w.cars.len(){if w.cars[i].stun>0{continue;}for k in 0..SLOTS{
  let Some(mut spec)=w.cars[i].deck.spec(k)else{continue;};if w.cars[i].deck.slots[k].cd>0{continue;}
  if spec.effect==Effect::Pull&&w.cars[i].deck.slots[k].card==Card::Magnet{spec.impulse*=1.0;}
  let aim=if w.cars[i].deck.aim.len()>0.1{w.cars[i].deck.aim}else{w.cars[i].heading};
  let Some((j,d))=target_for(w,i,k,spec,aim)else{continue;};
  if spec.flight==Flight::Beam{let mut p=projectile(w,i,k,Some(j),spec);p.p=w.cars[i].p;p.destination=w.cars[j].p;impact(w,p,w.cars[j].p,Some(j));}
  else if w.projectiles.len()+launches.len()<MAX_PROJECTILES{
   if matches!(w.cars[i].deck.slots[k].card,Card::Pulse|Card::Spiral){let card=w.cars[i].deck.slots[k].card;for pellet in 0..spec.pellets{if w.projectiles.len()+launches.len()>=MAX_PROJECTILES{break;}let mut p=projectile(w,i,k,Some(j),spec);let count=spec.pellets.max(1)as f32;let angle=if card==Card::Pulse{std::f32::consts::TAU*pellet as f32/count}else{(pellet as f32-(count-1.)*0.5)*0.22};p.velocity=rotate(aim*spec.speed,angle);p.target=None;p.damage=spec.damage/count;p.impulse=spec.impulse/count.sqrt();launches.push(p);}}
   else if spec.flight==Flight::Mine{let mut p=projectile(w,i,k,Some(j),spec);p.destination=w.cars[j].p;p.p=w.cars[i].p+aim*d.min(8.);p.arming=45;launches.push(p);}
   else if spec.pellets>1{for pellet in 0..spec.pellets{if w.projectiles.len()+launches.len()>=MAX_PROJECTILES{break;}let mut p=projectile(w,i,k,Some(j),spec);let center=(spec.pellets-1)as f32*0.5;let angle=(pellet as f32-center)*0.085;p.velocity=rotate(p.velocity,angle);p.damage=spec.damage/spec.pellets as f32;p.impulse=spec.impulse/(spec.pellets as f32).sqrt();p.ttl=spec.ttl;launches.push(p);}}
   else{launches.push(projectile(w,i,k,Some(j),spec));}
  }
  w.cars[i].deck.slots[k].cd=spec.cooldown;w.cars[i].deck.shots+=1;w.cars[i].deck.last_shot=w.tick;w.cars[i].deck.last_target=Some(j);
 }}
 w.projectiles.extend(launches);
}
#[cfg(test)]mod tests{
 use super::*;use super::super::{Role,World};
 fn arena(card:Card,distance:f32)->World{let mut w=World::new(9,Role::Ares);for c in &mut w.cars{c.p=V::new(60.,60.);c.deck.slots=[Slot::default();SLOTS];}w.cars[0].p=V::new(0.,0.);w.cars[0].deck.slots[0]=Slot{card,rank:1,cd:0};w.cars[0].deck.aim=V::new(1.,0.);w.cars[5].p=V::new(distance,0.);w}
 #[test]fn distance_bands_are_distinct_and_have_counterplay(){let d=Deck::default();let close=Card::Scatter.spec().unwrap();let far=Card::Mortar.spec().unwrap();assert!(close.max_range<far.min_range);assert!(far.windup==0&&far.splash>close.splash);assert!(Card::Rocket.spec().unwrap().turn_rate>0.);assert!(Card::Rail.spec().unwrap().windup>0);assert!(Card::Mine.spec().unwrap().ttl>300);assert!(d.preferred_range().is_some());}
 #[test]fn preferred_range_weights_damage_weapons_and_ignores_support_beams(){let mut d=Deck::default();d.slots=[Slot{card:Card::Rescue,rank:1,cd:0},Slot{card:Card::Repair,rank:1,cd:0},Slot{card:Card::Rail,rank:1,cd:0},Slot{card:Card::Empty,rank:0,cd:0},Slot{card:Card::Empty,rank:0,cd:0},Slot{card:Card::Empty,rank:0,cd:0}];assert_eq!(d.preferred_range(),Some(29.));d.slots[3]=Slot{card:Card::Scatter,rank:1,cd:0};let r=d.preferred_range().unwrap();assert!(r<20.&&r>5.);}
#[test]fn active_synergy_contract_reports_ordered_build_effects(){let mut d=Deck::default();d.slots=[Slot{card:Card::Magnet,rank:1,cd:0},Slot{card:Card::Cannon,rank:1,cd:0},Slot{card:Card::Repair,rank:1,cd:0},Slot{card:Card::Rescue,rank:1,cd:0},Slot::default(),Slot::default()];let synergies=d.active_synergies();assert!(synergies.contains(&"magnet_followup"));assert!(synergies.contains(&"rescue_extraction"));d.slots.swap(2,3);assert!(d.active_synergies().contains(&"field_medic"));let mut amplified=Deck::default();amplified.slots[0]=Slot{card:Card::Primer,rank:1,cd:0};amplified.slots[1]=Slot{card:Card::Repair,rank:1,cd:0};assert!(amplified.active_synergies().contains(&"primer_amplifier"));}
#[test]fn linked_slots_are_visible_on_both_ends_of_each_combo(){let mut d=Deck::default();d.slots=[Slot{card:Card::Magnet,rank:1,cd:0},Slot{card:Card::Cannon,rank:1,cd:0},Slot{card:Card::Repair,rank:1,cd:0},Slot{card:Card::Rescue,rank:1,cd:0},Slot{card:Card::Relay,rank:1,cd:0},Slot::default()];for i in 0..5{assert!(d.slot_linked(i),"slot {i} should be part of a live link");}assert!(!d.slot_linked(5));d.slots.swap(0,1);assert!(!d.slot_linked(0));assert!(!d.slot_linked(1));}
#[test]fn expired_combo_marks_are_removed_from_game_state(){let mut w=arena(Card::Magnet,8.);w.tick=101;w.cars[0].deck.mark=Some((1,5,100));let inputs=[super::super::Input::default();10];step(&mut w,&inputs);assert!(w.cars[0].deck.mark.is_none());}
#[test]fn deck_builder_values_harpoon_emp_and_support_ordered_chains(){for producer in [Card::Harpoon,Card::Emp]{let mut linked=Deck::default();linked.slots[0]=Slot{card:producer,rank:1,cd:0};linked.slots[1]=Slot{card:Card::Flak,rank:1,cd:0};let mut separated=linked.clone();separated.slots.swap(0,2);assert!(linked.score(Role::Nemesis)>separated.score(Role::Nemesis));}let mut extraction=Deck::default();extraction.slots[0]=Slot{card:Card::Repair,rank:1,cd:0};extraction.slots[1]=Slot{card:Card::Rescue,rank:1,cd:0};let mut reversed=extraction.clone();reversed.slots.swap(0,1);assert!(extraction.score(Role::Hephaestus)>reversed.score(Role::Hephaestus));}
#[test]fn bot_editor_reorders_separated_control_and_support_chains(){let mut hunter=Deck::default();hunter.slots=[Slot{card:Card::Magnet,rank:1,cd:0},Slot::default(),Slot{card:Card::Cannon,rank:1,cd:0},Slot::default(),Slot::default(),Slot::default()];let before=hunter.score(Role::Nemesis);let(swap,_,_)=hunter.bot_edit(Role::Nemesis);assert!(swap.is_some());let[a,b]=swap.unwrap();hunter.swap(a,b);assert!(hunter.score(Role::Nemesis)>before);assert!(hunter.active_synergies().contains(&"magnet_followup"));let mut medic=Deck::default();medic.slots=[Slot{card:Card::Repair,rank:1,cd:0},Slot::default(),Slot{card:Card::Rescue,rank:1,cd:0},Slot::default(),Slot::default(),Slot::default()];let before=medic.score(Role::Hephaestus);let(swap,_,_)=medic.bot_edit(Role::Hephaestus);assert!(swap.is_some());let[a,b]=swap.unwrap();medic.swap(a,b);assert!(medic.score(Role::Hephaestus)>before);assert!(medic.active_synergies().contains(&"rescue_extraction"));}
#[test]fn deck_builder_prefers_magnet_before_a_damage_weapon(){let mut linked=Deck::default();linked.slots[0]=Slot{card:Card::Magnet,rank:1,cd:0};linked.slots[1]=Slot{card:Card::Cannon,rank:1,cd:0};let mut unlinked=linked.clone();unlinked.slots.swap(0,1);assert!(linked.score(super::super::Role::Nemesis)>unlinked.score(super::super::Role::Nemesis));}
#[test]fn harpoon_and_emp_prime_the_next_offensive_slot(){for producer in [Card::Harpoon,Card::Emp]{let mut w=arena(producer,8.);w.cars[0].deck.slots[0]=Slot{card:producer,rank:1,cd:0};w.cars[0].deck.slots[1]=Slot{card:Card::Cannon,rank:1,cd:0};let effect=if producer==Card::Harpoon{Effect::Pull}else{Effect::Emp};let p=Projectile{owner:0,team:0,slot:0,card:producer,flight:Flight::Bolt,effect,turn_rate:0.,p:V::new(8.,0.),origin:V::default(),velocity:V::new(1.,0.),target:Some(5),destination:V::new(8.,0.),max_range:22.,age:1,ttl:70,warmup:0,arming:0,splash:0.,damage:1.,impulse:if producer==Card::Harpoon{-2.2}else{0.9},pierce:0,last_hit:None,travelled:8.};impact(&mut w,p,p.p,Some(5));assert_eq!(w.cars[0].deck.mark.map(|m|(m.0,m.1)),Some((1,5)));let spec=w.cars[0].deck.spec(1).unwrap();assert_eq!(target_for(&w,0,1,spec,V::new(1.,0.)).unwrap().0,5);}}
#[test]fn repair_rescue_order_creates_distinct_support_profiles(){let mut d=Deck::default();d.slots[0]=Slot{card:Card::Repair,rank:1,cd:0};d.slots[1]=Slot{card:Card::Rescue,rank:1,cd:0};let rescue=d.spec(1).unwrap();assert!(rescue.max_range>18.&&rescue.impulse< -1.5);d.slots.swap(0,1);let repair=d.spec(1).unwrap();assert!(repair.damage>9.);}
#[test]fn repair_rank_and_rescue_predecessor_scale_real_healing(){let mut w=arena(Card::Repair,8.);w.cars[0].deck.slots[0]=Slot{card:Card::Rescue,rank:1,cd:0};w.cars[0].deck.slots[1]=Slot{card:Card::Repair,rank:2,cd:0};w.cars[1].p=V::new(6.,0.);w.cars[1].team=0;w.cars[1].hp=50.;let spec=w.cars[0].deck.spec(1).unwrap();let p=projectile(&w,0,1,Some(1),spec);let center=w.cars[1].p;impact(&mut w,p,center,Some(1));assert!(w.cars[1].hp>62.);}
#[test]fn ordered_primer_relay_and_magnet_synergies_change_weapon_profile(){let mut d=Deck::default();let base=d.spec(1).unwrap();assert!(base.damage>3.0);assert_eq!(base.cooldown,150);d.slots[0].card=Card::Relay;let linked=d.spec(1).unwrap();assert!(linked.max_range>base.max_range);d.slots[2].card=Card::Relay;assert!(d.spec(1).unwrap().cooldown<base.cooldown);d.slots[0].card=Card::Magnet;assert!(d.spec(1).unwrap().impulse>0.0);}
 #[test]fn projectile_does_not_hit_instantly_and_travels_before_damage(){let mut w=arena(Card::Cannon,12.);let hp=w.cars[5].hp;let p=Projectile{owner:0,team:0,slot:0,card:Card::Cannon,flight:Flight::Bolt,effect:Effect::Kinetic,turn_rate:0.,p:V::default(),origin:V::default(),velocity:V::new(34.,0.),target:Some(5),destination:V::new(12.,0.),max_range:24.,age:0,ttl:70,warmup:0,arming:0,splash:0.55,damage:3.,impulse:0.45,pierce:0,last_hit:None,travelled:0.};w.projectiles.push(p);advance(&mut w);assert_eq!(w.cars[5].hp,hp);assert!(w.projectiles[0].p.x>0.5);for _ in 0..30{advance(&mut w);}assert!(w.cars[5].hp<hp);assert!(w.weapon_hits>0);}
 #[test]fn minimum_range_prevents_long_gun_from_being_a_melee_weapon(){let mut w=arena(Card::Mortar,5.);let mut a=[super::super::Input::default();10];a[0].aim=Some(V::new(1.,0.));step(&mut w,&a);assert!(w.projectiles.is_empty());assert_eq!(w.cars[0].deck.shots,0);}
 #[test]fn mine_is_harmless_until_armed_then_triggers_on_proximity(){let mut w=arena(Card::Mine,8.);w.cars[5].p=V::new(7.,0.);let mut a=[super::super::Input::default();10];a[0].aim=Some(V::new(1.,0.));step(&mut w,&a);assert_eq!(w.cars[5].hp,100.);for _ in 0..44{step(&mut w,&a);}assert_eq!(w.cars[5].hp,100.);step(&mut w,&a);assert!(w.cars[5].hp<100.);}
 #[test]fn emp_jam_suppresses_repair_beams_until_the_disruption_ends(){let mut w=arena(Card::Repair,8.);w.cars[0].deck.slots[0]=Slot{card:Card::Repair,rank:1,cd:0};w.cars[1].p=V::new(6.,0.);w.cars[1].team=0;w.cars[1].hp=50.;w.cars[1].jam_ticks=30;let mut a=[super::super::Input::default();10];a[0].aim=Some(V::new(1.,0.));step(&mut w,&a);assert_eq!(w.cars[1].hp,50.);assert_eq!(w.cars[0].deck.shots,0);w.cars[1].jam_ticks=0;step(&mut w,&a);assert!(w.cars[1].hp>50.);assert!(w.cars[0].deck.supported>0);}
#[test]fn repair_beam_only_repairs_eligible_teammates(){let mut w=arena(Card::Repair,8.);w.cars[0].deck.slots[0]=Slot{card:Card::Repair,rank:1,cd:0};w.cars[1].p=V::new(6.,0.);w.cars[1].team=0;w.cars[1].hp=50.;w.cars[5].p=V::new(5.,1.);let mut a=[super::super::Input::default();10];a[0].aim=Some(V::new(1.,0.));step(&mut w,&a);assert!(w.cars[1].hp>50.);assert_eq!(w.cars[5].hp,100.);}
 #[test]fn emp_applies_energy_and_drift_disruption_without_hard_stun(){let mut w=arena(Card::Emp,10.);w.cars[5].energy=60.;w.cars[5].drift_charge=0.8;let p=Projectile{owner:0,team:0,slot:0,card:Card::Emp,flight:Flight::Bolt,effect:Effect::Emp,turn_rate:0.,p:V::default(),origin:V::default(),velocity:V::new(1.,0.),target:Some(5),destination:V::new(10.,0.),max_range:20.,age:1,ttl:10,warmup:0,arming:0,splash:4.,damage:1.,impulse:0.9,pierce:0,last_hit:None,travelled:0.};impact(&mut w,p,V::new(10.,0.),Some(5));assert!(w.cars[5].energy<60.);assert!(w.cars[5].drift_charge<0.8);assert!(w.cars[5].jam_ticks>0);assert_eq!(w.cars[5].stun,0);}
 #[test]fn magnet_combo_prioritizes_the_marked_target_over_a_nearer_enemy(){let mut w=arena(Card::Magnet,8.);w.cars[0].deck.slots[0]=Slot{card:Card::Magnet,rank:1,cd:0};w.cars[0].deck.slots[1]=Slot{card:Card::Cannon,rank:1,cd:0};w.cars[5].p=V::new(8.,0.);w.cars[6].p=V::new(10.,0.);w.cars[0].deck.mark=Some((1,6,500));let spec=w.cars[0].deck.spec(1).unwrap();assert_eq!(target_for(&w,0,1,spec,V::new(1.,0.)).unwrap().0,6);}
#[test]fn magnet_and_harpoon_pull_toward_the_firing_vehicle(){let mut w=arena(Card::Magnet,8.);let p=Projectile{owner:0,team:0,slot:0,card:Card::Magnet,flight:Flight::Bolt,effect:Effect::Pull,turn_rate:0.,p:V::new(8.,0.),origin:V::default(),velocity:V::new(1.,0.),target:Some(5),destination:V::new(8.,0.),max_range:22.,age:1,ttl:58,warmup:0,arming:0,splash:0.,damage:0.,impulse:-1.1,pierce:0,last_hit:None,travelled:8.};impact(&mut w,p,p.p,Some(5));assert!(w.cars[5].v.x<0.);}
#[test]fn magnet_marks_and_empowers_the_next_slot_hit(){let mut w=arena(Card::Magnet,8.);w.cars[0].deck.slots[0]=Slot{card:Card::Magnet,rank:1,cd:0};w.cars[0].deck.slots[1]=Slot{card:Card::Cannon,rank:1,cd:180};let mut a=[super::super::Input::default();10];a[0].aim=Some(V::new(1.,0.));step(&mut w,&a);for _ in 0..20{step(&mut w,&a);}assert!(w.cars[0].deck.mark.is_some());w.cars[0].deck.slots[1].cd=0;for _ in 0..25{step(&mut w,&a);}assert_eq!(w.cars[0].deck.linked,1);assert!(w.cars[0].deck.mark.is_none());}
#[test]fn rocket_lock_breaks_on_smoke_and_turning_is_bounded(){let mut w=arena(Card::Rocket,20.);let p=Projectile{owner:0,team:0,slot:0,card:Card::Rocket,flight:Flight::Guided,effect:Effect::Explosive,turn_rate:0.035,p:V::default(),origin:V::default(),velocity:V::new(12.,0.),target:Some(5),destination:V::new(20.,0.),max_range:34.,age:0,ttl:210,warmup:0,arming:0,splash:2.8,damage:6.,impulse:1.8,pierce:0,last_hit:None,travelled:0.};w.cars[5].smoke_ticks=100;w.projectiles.push(p);advance(&mut w);assert_eq!(w.projectiles[0].target,None);assert!((w.projectiles[0].velocity.x-12.).abs()<0.001);assert!(w.projectiles[0].p.x>0.1);}
#[test]fn mortar_telegraph_is_a_fixed_point_that_can_be_dodged(){let mut w=arena(Card::Mortar,10.);w.cars[5].p=V::new(10.,0.);w.cars[6].p=V::new(10.,1.);let p=Projectile{owner:0,team:0,slot:0,card:Card::Mortar,flight:Flight::Mortar,effect:Effect::Explosive,turn_rate:0.,p:V::default(),origin:V::default(),velocity:V::new(10.,0.),target:Some(5),destination:V::new(10.,0.),max_range:44.,age:0,ttl:2,warmup:0,arming:0,splash:4.4,damage:8.,impulse:2.2,pierce:0,last_hit:None,travelled:0.};w.projectiles.push(p);advance(&mut w);assert_eq!(w.cars[5].hp,100.);w.cars[5].p=V::new(18.,0.);advance(&mut w);assert_eq!(w.cars[5].hp,100.);assert!(w.cars[6].hp<100.);}
#[test]fn rail_windup_is_visible_and_the_shot_only_moves_after_charge(){let mut w=arena(Card::Rail,12.);let p=Projectile{owner:0,team:0,slot:0,card:Card::Rail,flight:Flight::Rail,effect:Effect::Kinetic,turn_rate:0.,p:V::default(),origin:V::default(),velocity:V::new(76.,0.),target:Some(5),destination:V::new(12.,0.),max_range:38.,age:0,ttl:64,warmup:24,arming:0,splash:0.,damage:7.5,impulse:1.6,pierce:1,last_hit:None,travelled:0.};w.projectiles.push(p);for _ in 0..10{advance(&mut w);}assert_eq!(w.projectiles[0].p.x,0.);assert_eq!(w.cars[5].hp,100.);for _ in 0..30{advance(&mut w);}assert!(w.cars[5].hp<100.);}
#[test]fn flak_splash_hits_nearby_enemies_but_never_friendly_units(){let mut w=arena(Card::Flak,12.);w.cars[6].p=V::new(13.5,0.);w.cars[1].p=V::new(12.,0.);w.cars[1].team=0;let mut a=[super::super::Input::default();10];a[0].aim=Some(V::new(1.,0.));for _ in 0..45{step(&mut w,&a);}assert!(w.cars[5].hp<100.);assert!(w.cars[6].hp<100.);assert_eq!(w.cars[1].hp,100.);}
#[test]fn maximum_weapon_range_prevents_new_lock_beyond_the_band(){let mut w=arena(Card::Cannon,25.);let mut a=[super::super::Input::default();10];a[0].aim=Some(V::new(1.,0.));step(&mut w,&a);assert_eq!(w.cars[0].deck.shots,0);assert!(w.projectiles.is_empty());}
#[test]fn mine_expires_without_triggering_after_its_lifetime(){let mut w=arena(Card::Mine,8.);let p=Projectile{owner:0,team:0,slot:0,card:Card::Mine,flight:Flight::Mine,effect:Effect::Explosive,turn_rate:0.,p:V::new(8.,0.),origin:V::default(),velocity:V::default(),target:Some(5),destination:V::new(8.,0.),max_range:14.,age:599,ttl:600,warmup:0,arming:45,splash:3.8,damage:6.,impulse:2.5,pierce:0,last_hit:None,travelled:0.};w.projectiles.push(p);advance(&mut w);assert!(w.projectiles.is_empty());assert_eq!(w.cars[5].hp,100.);}
#[test]fn enemy_projectiles_never_damage_friendly_cars(){let mut w=arena(Card::Cannon,8.);w.cars[1].p=V::new(8.,0.);w.cars[1].team=0;let p=Projectile{owner:0,team:0,slot:0,card:Card::Cannon,flight:Flight::Bolt,effect:Effect::Kinetic,turn_rate:0.,p:V::new(8.,0.),origin:V::default(),velocity:V::new(1.,0.),target:Some(1),destination:V::new(8.,0.),max_range:24.,age:1,ttl:10,warmup:0,arming:0,splash:0.,damage:5.,impulse:1.,pierce:0,last_hit:None,travelled:0.};impact(&mut w,p,p.p,Some(1));assert_eq!(w.cars[1].hp,100.);}

 #[test]fn pulse_ring_emits_evenly_spaced_projectiles_with_safe_gaps(){let mut w=arena(Card::Pulse,20.);let mut inputs=[super::super::Input::default();10];inputs[0].aim=Some(V::new(1.,0.));step(&mut w,&inputs);assert_eq!(w.projectiles.len(),12);assert!(w.projectiles.iter().all(|p|p.target.is_none()));let mut angles:Vec<f32>=w.projectiles.iter().map(|p|p.velocity.z.atan2(p.velocity.x)).collect();angles.sort_by(f32::total_cmp);for i in 0..angles.len(){let next=if i+1<angles.len(){angles[i+1]}else{angles[0]+std::f32::consts::TAU};assert!((next-angles[i]-std::f32::consts::TAU/12.).abs()<0.001);}}
 #[test]fn spiral_projectile_curves_by_a_bounded_fixed_angle(){let mut w=arena(Card::Spiral,20.);let mut inputs=[super::super::Input::default();10];inputs[0].aim=Some(V::new(1.,0.));step(&mut w,&inputs);assert_eq!(w.projectiles.len(),2);for p in &mut w.projectiles{p.warmup=0;}let before=w.projectiles[0].velocity;advance(&mut w);let after=w.projectiles[0].velocity;let delta=(after.z.atan2(after.x)-before.z.atan2(before.x)+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI;assert!((delta-0.045).abs()<0.001);}
 #[test]fn seeker_swarm_turn_rate_is_limited_per_simulation_tick(){let mut w=arena(Card::SeekerSwarm,24.);let mut inputs=[super::super::Input::default();10];inputs[0].aim=Some(V::new(1.,0.));step(&mut w,&inputs);assert_eq!(w.projectiles.len(),3);w.cars[5].p=V::new(24.,20.);for p in &mut w.projectiles{p.warmup=0;}let before=w.projectiles[0].velocity;advance(&mut w);let after=w.projectiles[0].velocity;let delta=(after.z.atan2(after.x)-before.z.atan2(before.x)+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI;assert!(delta.abs()<=0.036);}
}
