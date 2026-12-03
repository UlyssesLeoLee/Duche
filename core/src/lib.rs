use serde::{Serialize, Deserialize};
pub mod catalog;
pub mod arena;
pub mod traffic;
pub mod combat;
pub mod director;
pub mod build;
use build::{Branch,ReleaseEvent};
use director::{Formation,Difficulty};
use combat::Pending;
use traffic::{Flow,Pattern};
use catalog::{Weapon,Vehicle,Sector,Gear};
pub const DT: f32 = 1.0/30.0;
pub const LANES: i32 = 3;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Behavior { CutIn, BrakeCheck, Weave, WrongWay, Block }
impl Behavior {
 pub fn label(self)-> &'static str {match self{Self::CutIn=>"CUT IN",Self::BrakeCheck=>"BRAKE CHECK",Self::Weave=>"WEAVING",Self::WrongWay=>"WRONG WAY",Self::Block=>"BLOCKING"}}
 fn duration(self)->u32 {match self{Self::CutIn=>24,Self::BrakeCheck=>18,Self::Weave=>30,Self::WrongWay=>75,Self::Block=>60}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub enum Rank {#[default] Normal,Elite,Boss}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Car {pub id:u64,pub lane:i32,pub x:f32,pub pos:f32,pub speed:f32,pub cruise:f32,pub hp:u32,pub max_hp:u32,pub behavior:Option<Behavior>,pub until:u64,pub next:u64,pub variant:u8,pub can_misbehave:bool,pub horn_until:u64,pub horn_next:u64,pub rank:Rank,pub stress:u16,pub was_queued:bool,pub credited:bool,pub blocker:Option<u64>,pub release_until:u64,pub formed:bool,pub release_event:u64}
impl Car {pub fn vulnerable(&self,tick:u64)->bool {self.hp>0&&(tick<self.horn_until||(self.behavior.is_some()&&tick<self.until&&(self.behavior!=Some(Behavior::WrongWay)||self.speed < -0.1)))}}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Part {pub id:u64,pub lane:i32,pub pos:f32,pub value:u32}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Hit {pub x:f32,pub pos:f32,pub source_x:f32,pub source_pos:f32,pub killed:bool,pub kind:u8,pub damage:u32,pub critical:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum Upgrade {Damage,Rate,Range,Magnet,Multishot,Mobility,Armor,Repair,HornAmp,Capacitor,Critical,Recharge,Score,Evolve,Mastery,Branch(Branch),Weapon(Weapon)}
impl Upgrade {pub fn gear(self)->Option<Gear>{match self{Self::Damage=>Some(Gear::HeavyCaliber),Self::Rate=>Some(Gear::Overclock),Self::Range=>Some(Gear::LongShot),Self::Magnet=>Some(Gear::Magnet),Self::Multishot=>Some(Gear::SplitFire),Self::Mobility=>Some(Gear::Turbo),Self::Armor=>Some(Gear::Armor),Self::HornAmp=>Some(Gear::PressureValve),Self::Capacitor=>Some(Gear::FastCapacitor),_=>None}}pub fn rarity(self)->u8{match self{Self::Mastery=>4,Self::Evolve=>3,Self::Branch(_)=>3,Self::Critical|Self::Weapon(_)=>2,Self::Multishot|Self::Capacitor|Self::Armor=>1,_=>0}}pub fn label(self)->&'static str{match self{Self::Damage=>"HEAVY CALIBER +16 DMG",Self::Rate=>"OVERCLOCK -2 TICKS",Self::Range=>"LONG SHOT +65 RANGE",Self::Magnet=>"SALVAGE MAGNET +48",Self::Multishot=>"SPLIT FIRE +1 TARGET",Self::Mobility=>"TURBO +12 SPEED",Self::Armor=>"ARMOR -15% DAMAGE",Self::Repair=>"REPAIR +30 ARMOR",Self::HornAmp=>"HORN AMP +8 PRESSURE",Self::Capacitor=>"CAPACITOR -15 TICKS",Self::Critical=>"RARE / CRITICAL +10%",Self::Recharge=>"SUPPLY / FULL ENERGY",Self::Score=>"BANK / +200 SCORE",Self::Evolve=>"LEGENDARY / EVOLVE WEAPON",Self::Mastery=>"MYTHIC / WEAPON MASTERY",Self::Branch(b)=>match b{Branch::None=>"NONE",Branch::Siege=>"SIEGE / HEAVY BURST",Branch::Tempo=>"TEMPO / SKILL RECHARGE",Branch::Recovery=>"RECOVERY / FLOW REWARDS"},Self::Weapon(w)=>w.name()}}}
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize)]
pub struct Input {pub lane_delta:i32,pub fire:bool,pub choice:Option<usize>,pub restart:bool,pub horn:bool,#[serde(default)] pub flash:bool,#[serde(default)] pub burst:bool,#[serde(default)] pub rail:bool,#[serde(default)] pub ultimate:bool,#[serde(default)] pub throttle:i8,#[serde(default)] pub vehicle:Option<Vehicle>,#[serde(default)] pub difficulty:Option<Difficulty>,#[serde(default)]pub reroll:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct World {pub rerolls:u32,pub traffic_credit:f32,pub deliberate_wait:f32,pub branch:Branch,pub releases:Vec<ReleaseEvent>,pub next_release:u64,pub formation_count:u32,pub difficulty:Difficulty,pub formation:Formation,pub next_formation:u64,pub mastery:u32,pub horn_success:u32,pub energy:u32,pub heat:u32,pub overheated_until:u64,pub pending:Vec<Pending>,pub flash_streak:u32,pub last_flash:u64,pub pressure_damage:u32,pub flow:Flow,pub evolved:bool,pub crit_chance:u32,pub wave_kills:u32,pub wave_started:u64,pub boss_spawned:bool,pub boss_defeated:bool,pub checkpoint:bool,pub checkpoint_ticks:u64,pub vehicle:Vehicle,pub weapon:Weapon,pub gear:Vec<Gear>,pub route:[Sector;5],pub armor_factor:u32,pub horn_power:f32,pub horn_cooldown:u64,pub flash_until:u64,pub flash_ready:u64,pub burst_ready:u64,pub rail_ready:u64,pub ultimate_ready:u64,pub next_fire:u64,pub integrity:u32,pub horn_until:u64,pub horn_ready:u64,pub pressured:bool,pub retaliation:bool,pub seed:u64,rng:u64,pub tick:u64,pub player_lane:i32,pub player_x:f32,pub pos:f32,pub speed:f32,pub cars:Vec<Car>,pub parts:Vec<Part>,pub hits:Vec<Hit>,pub damage:u32,pub rate:u64,pub range:f32,pub magnet:f32,pub multishot:usize,pub max_speed:f32,pub scrap:u32,pub level:u32,pub choices:Vec<Upgrade>,pub stage:u32,pub destroyed:u32,pub jam_seconds:f32,pub delay:f32,pub ended:bool,pub won:bool,pub message:String,next_id:u64,next_lane:u64,next_spawn:u64}
impl World {
 pub fn new(seed:u64)->Self{
 let mut route=Sector::ALL;let i=(seed%4+1) as usize;route.swap(1,i);let mut w=Self{rerolls:1,traffic_credit:9.,deliberate_wait:0.,branch:Branch::None,releases:vec![],next_release:1,formation_count:0,difficulty:Difficulty::Standard,formation:Formation::at(seed,0),next_formation:240,mastery:0,horn_success:0,energy:100,heat:0,overheated_until:0,pending:vec![],flash_streak:0,last_flash:0,pressure_damage:0,flow:Flow::default(),evolved:false,crit_chance:10,wave_kills:0,wave_started:0,boss_spawned:false,boss_defeated:false,checkpoint:false,checkpoint_ticks:0,vehicle:Vehicle::Vanguard,weapon:Weapon::Cannon,gear:vec![],route,armor_factor:100,horn_power:36.,horn_cooldown:90,flash_until:0,flash_ready:0,burst_ready:0,rail_ready:0,ultimate_ready:0,integrity:100,horn_until:0,horn_ready:0,pressured:false,retaliation:false,seed,rng:seed.max(1),tick:0,player_lane:1,player_x:1.,pos:0.,speed:0.,cars:vec![],parts:vec![],hits:vec![],damage:24,rate:8,range:260.,magnet:100.,multishot:1,max_speed:75.,scrap:0,level:0,choices:vec![],stage:1,destroyed:0,jam_seconds:0.,delay:0.,ended:false,won:false,message:"WAIT FOR RED / HOLD SPACE".into(),next_id:1,next_fire:0,next_lane:0,next_spawn:0};
 for row in 0..5{for lane in 0..3{w.spawn(lane,85.+row as f32*85.);}}
 for c in &mut w.cars{if c.pos<180.{c.cruise=9.;}}
 w.cars[1].can_misbehave=true;w.cars[1].next=35;w
 }
 fn random(&mut self)->u64{let mut x=self.rng;x^=x<<13;x^=x>>7;x^=x<<17;self.rng=x;x}
 fn roll(&mut self,n:u64)->u64{self.random()%n}
 fn id(&mut self)->u64{let id=self.next_id;self.next_id+=1;id}
 fn spawn(&mut self,lane:i32,pos:f32){let id=self.id();let variant=self.roll(5) as u8;let cruise=12.+self.roll(48) as f32;let hp=48+12*(self.stage-1);let next=self.tick+25+self.roll(180);let bonus=self.sector().rules().2;let can_misbehave=self.roll(100)<(42+5*self.stage as u64+bonus).min(80);self.cars.push(Car{id,lane,x:lane as f32,pos,speed:cruise,cruise,hp,max_hp:hp,behavior:None,until:0,next,variant,can_misbehave,horn_until:0,horn_next:next+45,rank:Rank::Normal,stress:0,was_queued:false,credited:false,blocker:None,release_until:0,formed:false,release_event:0});}
 pub fn trip_left(&self)->u64{self.difficulty.trip().saturating_sub(self.tick)/30}
 pub fn formation_next(&self)->Formation{Formation::at(self.seed,self.formation_count as u64+1)}
 pub fn quota(&self)->u32{self.stage+2}
 pub fn boss_required(&self)->bool{matches!(self.stage,3|5)}
 pub fn gate(&self)->f32{self.stage as f32*650.}
 pub fn wave_clear(&self)->bool{!self.boss_required()||self.boss_defeated}
 pub fn pattern(&self)->Pattern{traffic::pattern(self.tick,self.stage)}
 pub fn signal_red(&self)->bool{traffic::red_signal(self.tick,self.stage)}
 pub fn signal_line(&self)->f32{self.gate()-145.}
 pub fn lane_pressure(&self,lane:i32)->u32{self.cars.iter().filter(|c|c.lane==lane&&(c.pos-self.pos).abs()<260.).map(|c|if c.speed<12.{2}else{1}).sum::<u32>().min(20)}
 pub fn sector(&self)->Sector{self.route[(self.stage.clamp(1,5)-1) as usize]}
 pub fn primary_range(&self)->f32{self.range*self.weapon.stats().2*if self.evolved&&self.weapon==Weapon::Railgun{1.25}else{1.}}
 pub fn cost(&self)->u32{3+self.level*2}
 pub fn step(&mut self,input:Input){
 if input.restart{let v=self.vehicle;let d=self.difficulty;*self=Self::new(self.seed.wrapping_add(1));self.select_vehicle(v);self.difficulty=d;return;}
 if self.tick==0{if let Some(v)=input.vehicle{self.select_vehicle(v);}if let Some(d)=input.difficulty{self.difficulty=d;}}
 self.hits.clear();self.retaliation=false;self.pressured=false;
 if self.ended{return;}
 if !self.choices.is_empty(){if input.reroll&&self.rerolls>0&&!self.choices.iter().any(|u|matches!(u,Upgrade::Branch(_))){self.rerolls-=1;self.offer_upgrades();return;}if let Some(u)=input.choice.and_then(|i|self.choices.get(i)).copied(){self.apply(u);self.choices.clear();}return;}
 self.tick+=1;self.releases.retain(|e|self.tick<e.expires);self.energy=(self.energy+if self.tick%3==0{if self.branch==Branch::Tempo{2}else{1}}else{0}).min(100);self.heat=self.heat.saturating_sub(if self.tick%3==0{2}else{0});self.flow.expire(self.tick);let red=self.signal_red();let line=self.signal_line();let pattern=self.pattern();let (spawn_interval,speed_scale,_,closed_lane)=self.sector().rules();
 if self.tick>=self.next_formation{let next=self.formation_next();let lane=traffic::hot_lane(self.tick,self.stage);let slots=next.slots(lane);let shift=[0.,54.,108.,162.,216.].into_iter().find(|shift|slots.iter().all(|(l,offset,_)|!self.cars.iter().any(|c|c.lane==*l&&(c.pos-(self.pos+offset+shift)).abs()<48.)));
 if self.checkpoint||shift.is_some()&&self.traffic_credit>=slots.len() as f32{self.formation=next;self.next_formation=self.tick+240;self.formation_count+=1;if !self.checkpoint{self.traffic_credit-=slots.len() as f32;for(lane,offset,cruise)in slots{self.spawn(lane,self.pos+offset+shift.unwrap_or(0.));let c=self.cars.last_mut().unwrap();c.formed=true;c.cruise=cruise;c.speed=cruise;c.next=self.tick+30;c.can_misbehave=true;}}self.message=format!("TRAFFIC / {}",self.formation.name());}else{self.next_formation=self.tick+30;}}
 // A boss waits beyond the checkpoint, not in a permanent damageable state.
 if self.boss_required()&&!self.boss_spawned&&self.pos>=self.gate()-230. {
 let pos=self.gate()+58.;let lane=(0..LANES).find(|&lane|!self.cars.iter().any(|c|c.lane==lane&&(c.pos-pos).abs()<48.));
 if let Some(lane)=lane{self.spawn(lane,pos);let c=self.cars.last_mut().unwrap();c.rank=Rank::Boss;c.variant=4;c.hp=if self.stage==3{240}else{420};c.max_hp=c.hp;c.cruise=0.;c.speed=0.;c.can_misbehave=false;c.horn_next=self.tick+30;self.boss_spawned=true;self.message="BOSS AHEAD / WAIT FOR HORN".into();}
 }
 // Boss honks periodically; its quiet periods remain immune.
 for c in &mut self.cars{if c.rank==Rank::Boss&&self.tick>=c.horn_next{let phase=if c.hp*2<=c.max_hp{2}else{1};c.horn_until=self.tick+if phase==2{20}else{30};c.horn_next=self.tick+if phase==2{70}else{100};}}

 // Horn is a committed 24-tick action, not a toggle that can be exploited.
 if input.horn&&self.tick>=self.horn_ready{
 self.horn_until=self.tick+24;self.horn_ready=self.tick+self.horn_cooldown;
 self.message="HORN / EXPOSED".into();self.flow.intervention_until[self.player_lane as usize]=self.tick+100;
 }
 let horn_active=self.tick<self.horn_until;
 if input.flash&&self.tick>=self.flash_ready{self.flash_streak=if self.tick.saturating_sub(self.last_flash)<180{self.flash_streak.saturating_add(1).min(4)}else{1};self.last_flash=self.tick;self.flash_until=self.tick+12;self.flash_ready=self.tick+60+self.flash_streak as u64*12;self.message="HIGH BEAM / REQUEST PASSAGE".into();self.flow.intervention_until[self.player_lane as usize]=self.tick+100;}
 let flash_active=self.tick<self.flash_until;
 let front=self.cars.iter().enumerate().filter(|(_,c)|c.lane==self.player_lane&&c.pos>self.pos&&c.pos-self.pos<130.).min_by(|(_,a),(_,b)|a.pos.total_cmp(&b.pos)).map(|(i,_)|i);
 if horn_active {if let Some(i)=front{
 // Reaction never teleports a car or opens a violation without an actual behavior.
 self.pressured=true;
 // Safe acceleration is applied only during the horn below.
 if self.tick==self.horn_until-23 && self.cars[i].can_misbehave && self.roll(100)<(25+self.cars[i].stress as u64/4+(self.horn_power-36.).max(0.) as u64).min(85) {
 self.cars[i].horn_until=self.tick+18;self.cars[i].horn_next=self.tick+90;self.horn_success+=1;self.energy=(self.energy+12).min(100);
 }
 }}
 // NPCs can honk at stationary traffic. Only a live horn makes them vulnerable.
 let snapshot_horn=self.cars.clone();
 for i in 0..self.cars.len(){
 let c=&snapshot_horn[i];let gap=snapshot_horn.iter().filter(|o|o.lane==c.lane&&o.pos>c.pos).map(|o|o.pos-c.pos).chain((c.lane==self.player_lane&&self.pos>c.pos).then_some(self.pos-c.pos)).fold(f32::INFINITY,f32::min);
 if c.rank!=Rank::Boss&&self.tick>=c.horn_next&&c.speed<12.&&(gap<65.||self.checkpoint&&(c.pos-self.pos).abs()<260.){
 let next=self.tick+75+self.roll(120);self.cars[i].horn_next=next;
 if self.roll(100)<(15+c.stress as u64/3).min(85){self.cars[i].horn_until=self.tick+18;}
 }}
 // Only the player has weapons. NPC retaliation is abstract traffic pressure,
 // with one telegraphed damage pulse per committed horn, never outside it.
 if horn_active&&self.tick==self.horn_until-8{
 let nearby=self.cars.iter().filter(|c|(c.lane-self.player_lane).abs()<=1&&(c.pos-self.pos).abs()<100.).count() as u32;
 if nearby>0{let pressure=(4+nearby.min(4)*2+if self.difficulty==Difficulty::Expert{2}else{0}).min(14);let loss=(pressure*self.armor_factor/100).max(1);self.integrity=self.integrity.saturating_sub(loss);self.pressure_damage+=loss;self.retaliation=true;self.message=format!("COUNTER PRESSURE / -{loss} ARMOR");}
 }
 let mut changes=Vec::new();
 for i in 0..self.cars.len(){
 if self.cars[i].behavior.is_some()&&self.tick>=self.cars[i].until{self.cars[i].behavior=None;}
 if self.cars[i].can_misbehave&&self.cars[i].behavior.is_none()&&self.tick>=self.cars[i].next{
 let b=if self.cars[i].formed&&self.cars[i].stress>25{Behavior::BrakeCheck}else{match self.roll(5){0=>Behavior::CutIn,1=>Behavior::BrakeCheck,2=>Behavior::Weave,3=>Behavior::WrongWay,_=>Behavior::Block}};
 let stress=self.cars[i].stress as u64;let next=self.tick+b.duration() as u64+50+self.roll(130).saturating_sub(stress/3);
 let c=&mut self.cars[i];c.behavior=Some(b);c.until=self.tick+b.duration() as u64;c.next=next;
 if matches!(b,Behavior::CutIn|Behavior::Weave){changes.push(i);}
 }else if self.cars[i].behavior==Some(Behavior::Weave)&&self.cars[i].until==self.tick+15{changes.push(i);}
 }
 for i in changes{let c=&self.cars[i];let lane=if c.lane==2{1}else{c.lane+1};let pos=c.pos;
 let rear=self.cars.iter().filter(|o|o.lane==lane&&o.pos<pos).map(|o|pos-o.pos).chain((lane==self.player_lane&&self.pos<pos).then_some(pos-self.pos)).fold(f32::INFINITY,f32::min);
 let clearance=!(lane==self.player_lane&&(pos-self.pos).abs()<42.)&&!self.cars.iter().enumerate().any(|(j,o)|i!=j&&o.lane==lane&&(o.pos-pos).abs()<42.);
 let unsafe_change=rear<100.||c.behavior==Some(Behavior::Weave)&&rear<140.;
 if clearance&&unsafe_change{self.cars[i].lane=lane;}else if c.until==self.tick+c.behavior.unwrap().duration() as u64{self.cars[i].behavior=None;}}
 for i in 0..self.cars.len(){let c=&self.cars[i];if let Some(b)=c.behavior{if matches!(b,Behavior::BrakeCheck|Behavior::Block)&&c.until==self.tick+b.duration() as u64{
 let gap=self.cars.iter().filter(|o|o.lane==c.lane&&o.pos>c.pos).map(|o|o.pos-c.pos).fold(f32::INFINITY,f32::min);if gap<60.||c.speed<5.{self.cars[i].behavior=None;}
 }}}
 let d=input.lane_delta.clamp(-1,1);let dest=(self.player_lane+d).clamp(0,LANES-1);
 if d!=0&&self.tick>=self.next_lane&&!self.cars.iter().any(|c|c.lane==dest&&(c.pos-self.pos).abs()<48.){self.player_lane=dest;self.next_lane=self.tick+9;}
 self.player_x+=(self.player_lane as f32-self.player_x)*0.25;
 if let Some(i)=front{if !red&&(self.tick==self.horn_until.saturating_sub(23)||self.tick==self.flash_until.saturating_sub(11))&&self.cars[i].speed<12.{self.mark_release(self.cars[i].id);}}
 let snapshot=self.cars.clone();let mut recovered=Vec::new();
 for c in &mut self.cars{let desired=match c.behavior{Some(Behavior::BrakeCheck|Behavior::Block)=>0.,Some(Behavior::WrongWay)=>-22.,_=>if front.is_some_and(|i|snapshot[i].id==c.id){if horn_active{c.cruise.max(self.horn_power)}else if flash_active{c.cruise.max(27.-self.flash_streak as f32*3.)}else{c.cruise}}else{c.cruise}};let desired=if self.formation==Formation::Relief&&c.rank!=Rank::Boss&&c.behavior.is_none()&&!red&&c.cruise>0.{desired.max(24.)}else{desired};let mut delta=desired*DT;
 c.blocker=if c.speed<12.{snapshot.iter().filter(|o|o.id!=c.id&&o.lane==c.lane&&o.pos>c.pos&&o.pos-c.pos<65.).min_by(|a,b|a.pos.total_cmp(&b.pos)).map(|o|o.id)}else{None};
 if delta>=0.{let mut gap=f32::INFINITY;for o in &snapshot{if o.id!=c.id&&o.lane==c.lane&&o.pos>c.pos{gap=gap.min(o.pos-c.pos);}}if c.lane==self.player_lane&&self.pos>c.pos{gap=gap.min(self.pos-c.pos);}delta=delta.min((gap-42.).max(0.)*0.45).min(traffic::signal_gap(c.pos,line,red));}
 else{let mut gap=f32::INFINITY;for o in &snapshot{if o.id!=c.id&&o.lane==c.lane&&o.pos<c.pos{gap=gap.min(c.pos-o.pos);}}if c.lane==self.player_lane&&self.pos<c.pos{gap=gap.min(c.pos-self.pos);}delta=delta.max(-((gap-42.).max(0.))*0.45);}
 c.pos+=delta;c.speed=delta/DT;c.x+=(c.lane as f32-c.x)*0.25;if c.rank!=Rank::Boss{if c.speed<12.{c.stress=c.stress.saturating_add(1).min(240);c.was_queued=true;}else{c.stress=c.stress.saturating_sub(2);if c.was_queued&&!c.credited&&c.speed>=22.&&!c.vulnerable(self.tick)&&self.tick<c.release_until&&(c.pos-self.pos).abs()<260.&&self.flow.wave_released<12{c.credited=true;recovered.push(c.release_event);}}}}
 for id in recovered{if self.flow.wave_released>=12{break;}if let Some(e)=self.releases.iter_mut().find(|e|e.id==id&&self.tick<e.expires){self.flow.release();e.recovered+=1;if self.branch==Branch::Recovery{self.energy=(self.energy+5).min(100);self.flow.score+=25;}if e.recovered>=3&&!e.rewarded{e.rewarded=true;self.flow.breakers+=1;self.flow.score+=250;self.scrap+=2;if self.branch==Branch::Recovery{self.integrity=(self.integrity+6).min(100);}self.energy=(self.energy+10).min(100);self.flow.last_event="GRIDLOCK BREAKER!".into();}}}
 let gap=self.cars.iter().filter(|c|c.lane==self.player_lane&&c.pos>=self.pos).map(|c|c.pos-self.pos).fold(f32::INFINITY,f32::min);
 let requested=match input.throttle{-1=>0.,1=>self.max_speed*1.15,_=>self.max_speed};let requested=requested*speed_scale*if closed_lane==Some(self.player_lane){0.55}else{1.};let free_move=(requested*DT).min((gap-48.).max(0.)*0.45).min(traffic::signal_gap(self.pos,line,red));let move_by=free_move.min((self.gate()-self.pos).max(0.));self.pos+=move_by;self.traffic_credit=(self.traffic_credit+move_by/35.).min(12.);self.speed=move_by/DT;self.checkpoint=self.pos>=self.gate()-0.01;if self.checkpoint{self.checkpoint_ticks+=1;}
 let lawful_stop=red&&self.pos<line&&(line-self.pos)<100.;let could_move=gap>72.&&!lawful_stop&&!self.checkpoint;
 if input.throttle==-1&&could_move{self.deliberate_wait+=DT;self.delay+=DT*1.5;}else if free_move/DT<15.&&!self.checkpoint&&input.throttle!=-1&&!lawful_stop{self.jam_seconds+=DT;self.delay+=DT;}else if !self.checkpoint&&self.speed>=15.{self.delay=(self.delay-DT*0.5).max(0.);}
 self.resolve_pending();
 if input.ultimate&&self.energy>=45&&self.tick>=self.ultimate_ready&&self.attack(4,6,self.range*1.25,3){self.energy-=45;self.ultimate_ready=self.tick+600;}
 else if input.rail&&self.energy>=25&&self.tick>=self.rail_ready&&self.attack(3,1,self.range*1.6,2){self.energy-=25;self.rail_ready=self.tick+150;}
 else if input.burst&&self.energy>=15&&self.tick>=self.burst_ready&&self.attack(1,3,self.range*0.8,1){self.energy-=15;self.burst_ready=self.tick+90;}
 if input.fire&&self.tick>=self.next_fire{self.fire();}
 let mut fallen=vec![];self.cars.retain(|c|{if c.hp==0{fallen.push((c.lane,c.pos,c.max_hp,c.rank));false}else{true}});
 for (lane,pos,hp,rank) in fallen{let id=self.id();let value=1+(hp>=72) as u32+(self.roll(5)==0) as u32+match rank{Rank::Normal=>0,Rank::Elite=>2,Rank::Boss=>5};self.parts.push(Part{id,lane,pos,value});self.destroyed+=1;self.wave_kills+=1;if rank==Rank::Boss{self.boss_defeated=true;self.message="BOSS DOWN".into();}}
 let mut collected=0;self.parts.retain(|p|{let dx=(p.lane as f32-self.player_x)*82.;let dy=p.pos-self.pos;if dx*dx+dy*dy<=self.magnet*self.magnet{collected+=p.value;false}else{dy> -100.}});if self.gear_rank(Gear::Magnet)>0&&self.gear_rank(Gear::Turbo)>0&&collected>=2{collected+=1;}self.scrap+=collected;self.flow.salvage+=collected;
 if collected>0{self.message=format!("SALVAGED +{collected} SCRAP");}
 self.cars.retain(|c|c.pos>=self.pos-180.&&c.pos<=self.pos+850.);
 if self.tick>=self.next_spawn&&self.traffic_credit>=1.{let lane=if pattern==Pattern::Merge&&self.roll(100)<70{traffic::hot_lane(self.tick,self.stage)}else{self.roll(3) as i32};let pos=self.pos+if self.checkpoint{190.}else if pattern==Pattern::Rush{350.}else{530.};if !self.cars.iter().any(|c|c.lane==lane&&(c.pos-pos).abs()<48.){self.traffic_credit-=1.;self.spawn(lane,pos);let elite=self.stage>=2&&self.roll(100)<(12+5*self.stage as u64);if elite{let c=self.cars.last_mut().unwrap();c.rank=Rank::Elite;c.hp*=2;c.max_hp=c.hp;c.can_misbehave=true;}if self.checkpoint{let c=self.cars.last_mut().unwrap();c.can_misbehave=true;c.cruise=8.;c.next=self.tick+15;c.horn_next=self.tick+20;}}self.next_spawn=self.tick+match pattern{Pattern::Rush=>(spawn_interval*2/3).max(4),Pattern::Relief=>spawn_interval*2,_=>spawn_interval};}
 let clear=self.checkpoint&&self.wave_clear();let advance=clear&&self.stage<5;if advance{self.stage+=1;self.rerolls=(self.rerolls+1).min(2);self.flow.wave_released=0;self.releases.clear();self.flow.score+=300;self.wave_kills=0;self.wave_started=self.tick;self.boss_spawned=false;self.boss_defeated=false;self.checkpoint=false;self.checkpoint_ticks=0;self.traffic_credit=(self.traffic_credit+4.).min(12.);self.integrity=(self.integrity+12).min(100);self.delay=(self.delay-8.).max(0.);self.scrap+=2;self.message=format!("WAVE CLEAR / ENTER {}",self.sector().name());}
 if self.scrap>=self.cost()||advance{if self.scrap>=self.cost(){self.scrap-=self.cost();}self.level+=1;self.offer_upgrades();}
 if self.integrity==0{self.ended=true;self.won=false;}else if self.stage==5&&self.pos>=3250.-0.01&&self.wave_clear(){self.ended=true;self.won=true;self.flow.score+=1000+self.trip_left()*15;self.flow.score=self.flow.score.saturating_sub((self.deliberate_wait*20.) as u64);}else if self.delay>=self.difficulty.jam()||self.checkpoint_ticks>=1800||self.tick>=self.difficulty.trip(){self.ended=true;self.won=false;}
 }
 pub fn has_target(&self,range:f32)->bool{self.cars.iter().any(|c|c.vulnerable(self.tick)&&c.pos-self.pos>= -30.&&((c.x-self.player_x)*82.).hypot(c.pos-self.pos)<=range)}
 pub fn gear_rank(&self,g:Gear)->usize{self.gear.iter().filter(|x|**x==g).count()}
 pub fn gear_slots(&self)->Vec<(Gear,usize)>{let mut out=vec![];for &g in &self.gear{if g!=Gear::Repair&&!out.iter().any(|(x,_)|*x==g){out.push((g,self.gear_rank(g)));}}out}
 fn weapon_gear(w:Weapon)->Gear{match w{Weapon::Cannon=>Gear::HeavyCaliber,Weapon::Autocannon=>Gear::Overclock,Weapon::Shotgun=>Gear::SplitFire,Weapon::Railgun=>Gear::LongShot,Weapon::Arc=>Gear::Magnet,Weapon::Missile=>Gear::FastCapacitor}}
 fn gear_allowed(&self,g:Gear)->bool{let rank=self.gear_rank(g);let slots=self.gear_slots().len();let required=Self::weapon_gear(self.weapon);rank<3&&(rank>0||slots<6&&(self.evolved||slots<5||g==required||self.gear_rank(required)>0))}
 fn weapon_allowed(&self,w:Weapon)->bool{!self.evolved&&(self.gear_rank(Self::weapon_gear(w))>0||self.gear_slots().len()<6)}
 fn offer_upgrades(&mut self){self.choices.clear();
 let mut pool=vec![Upgrade::Recharge,Upgrade::Score,Upgrade::Damage,Upgrade::Rate,Upgrade::Range,Upgrade::Magnet,Upgrade::Multishot,Upgrade::Mobility,Upgrade::Armor,Upgrade::HornAmp,Upgrade::Capacitor];if self.integrity<100{pool.push(Upgrade::Repair);}if self.crit_chance<50{pool.push(Upgrade::Critical);}if self.armor_factor<=40{pool.retain(|u|*u!=Upgrade::Armor);}if self.horn_cooldown<=45{pool.retain(|u|*u!=Upgrade::Capacitor);}if !self.evolved{for w in Weapon::ALL{if w!=self.weapon&&self.weapon_allowed(w){pool.push(Upgrade::Weapon(w));}}}if self.rate<=3{pool.retain(|u|*u!=Upgrade::Rate);}if self.multishot>=3{pool.retain(|u|*u!=Upgrade::Multishot);}pool.retain(|u|u.gear().is_none_or(|g|self.gear_allowed(g)));if self.evolved&&self.branch==Branch::None{self.choices.extend([Upgrade::Branch(Branch::Siege),Upgrade::Branch(Branch::Tempo),Upgrade::Branch(Branch::Recovery)]);}else if self.evolution_ready(){self.choices.push(Upgrade::Evolve);}else if self.evolved&&self.mastery<3&&self.level>=5{self.choices.push(Upgrade::Mastery);}else if !self.evolved&&self.level>=2{let u=self.synergy_upgrade();if let Some(i)=pool.iter().position(|x|*x==u){self.choices.push(pool.remove(i));}}while self.choices.len()<3&&!pool.is_empty(){let i=self.roll(pool.len() as u64) as usize;self.choices.push(pool.remove(i));}while self.choices.len()<3{self.choices.push(Upgrade::Score);}}
 pub fn synergy_name(&self)->&'static str{if self.gear_rank(Gear::HeavyCaliber)>0&&self.gear_rank(Gear::SplitFire)>0{"SHATTER"}else if self.gear_rank(Gear::Overclock)>0&&self.gear_rank(Gear::FastCapacitor)>0{"DYNAMO"}else if self.gear_rank(Gear::Magnet)>0&&self.gear_rank(Gear::Turbo)>0{"SCAVENGER"}else{"-"}}
 pub fn synergy_upgrade(&self)->Upgrade{match self.weapon{Weapon::Cannon=>Upgrade::Damage,Weapon::Autocannon=>Upgrade::Rate,Weapon::Shotgun=>Upgrade::Multishot,Weapon::Railgun=>Upgrade::Range,Weapon::Arc=>Upgrade::Magnet,Weapon::Missile=>Upgrade::Capacitor}}
 pub fn evolution_ready(&self)->bool{!self.evolved&&self.level>=3&&self.gear.contains(&match self.weapon{Weapon::Cannon=>Gear::HeavyCaliber,Weapon::Autocannon=>Gear::Overclock,Weapon::Shotgun=>Gear::SplitFire,Weapon::Railgun=>Gear::LongShot,Weapon::Arc=>Gear::Magnet,Weapon::Missile=>Gear::FastCapacitor})}
 pub fn weapon_name(&self)->&'static str{if self.evolved{match self.weapon{Weapon::Cannon=>"HELLBREAKER",Weapon::Autocannon=>"HURRICANE",Weapon::Shotgun=>"THUNDERCLAP",Weapon::Railgun=>"LIGHTSPLITTER",Weapon::Arc=>"STORMCHAIN",Weapon::Missile=>"STARFALL"}}else{self.weapon.name()}}
 fn fire(&mut self){if self.weapon==Weapon::Autocannon&&self.tick<self.overheated_until{return;}let(mut dmg,mut rate,_,mut count)=self.weapon.stats();if self.evolved{dmg*=1.+self.mastery as f32*0.15;match self.weapon{Weapon::Cannon=>dmg*=1.8,Weapon::Autocannon=>{rate*=0.55;dmg*=1.35;},Weapon::Shotgun=>{count+=2;dmg*=1.35;},Weapon::Railgun=>dmg*=1.65,Weapon::Arc=>{count+=3;dmg*=1.25;},Weapon::Missile=>{count+=2;dmg*=1.5;}}}if self.evolved&&self.mastery>=2{count+=1;}let kind=match self.weapon{Weapon::Cannon=>0,Weapon::Autocannon=>4,Weapon::Shotgun=>5,Weapon::Railgun=>6,Weapon::Arc=>7,Weapon::Missile=>8};if self.attack_scaled((self.damage as f32*dmg).round() as u32,self.multishot.max(count),self.primary_range(),kind){self.next_fire=self.tick+((self.rate as f32*rate).round() as u64).max(2);if self.weapon==Weapon::Autocannon{self.heat=(self.heat+12).min(100);if self.heat>=100{self.overheated_until=self.tick+60;self.message="OVERHEAT / COOLING".into();}}}}
 fn attack(&mut self,mult:u32,count:usize,range:f32,kind:u8)->bool{self.attack_scaled(self.damage.saturating_mul(mult),count,range,kind)}
 fn mark_release(&mut self,id:u64){let mut chain=vec![id];for _ in 0..self.cars.len(){let next:Vec<_>=self.cars.iter().filter(|c|c.blocker.is_some_and(|b|chain.contains(&b))&&!chain.contains(&c.id)).map(|c|c.id).collect();if next.is_empty(){break;}chain.extend(next);}if self.releases.iter().any(|e|e.root==id&&self.tick<e.expires){return;}let event=self.next_release;self.next_release+=1;let mut assigned=false;for c in &mut self.cars{if c.id!=id&&chain.contains(&c.id)&&c.was_queued&&!c.credited&&self.tick>=c.release_until{c.release_until=self.tick+120;c.release_event=event;assigned=true;}}if assigned{self.releases.push(ReleaseEvent{id:event,root:id,expires:self.tick+120,recovered:0,rewarded:false});}}
 pub fn blocked_count(&self,id:u64)->usize{let mut chain=vec![id];for _ in 0..self.cars.len(){let next:Vec<_>=self.cars.iter().filter(|c|c.blocker.is_some_and(|b|chain.contains(&b))&&!chain.contains(&c.id)).map(|c|c.id).collect();if next.is_empty(){break;}chain.extend(next);}chain.len()-1}
 fn resolve_pending(&mut self){let pending=std::mem::take(&mut self.pending);for shot in pending{if shot.due>self.tick{self.pending.push(shot);continue;}if let Some(i)=self.cars.iter().position(|c|c.id==shot.id&&c.vulnerable(self.tick)&&combat::distance(c.x,c.pos,shot.source_x,shot.source_pos)<=shot.range){let start=self.hits.len();self.hit(i,shot.damage,shot.kind);if let Some(h)=self.hits.get_mut(start){h.source_x=shot.source_x;h.source_pos=shot.source_pos;}}}}
 fn attack_scaled(&mut self,damage:u32,count:usize,range:f32,kind:u8)->bool{let mut targets:Vec<(usize,f32)>=self.cars.iter().enumerate().filter_map(|(i,c)|{let dx=(c.x-self.player_x)*82.;let dy=c.pos-self.pos;let d=dx.hypot(dy);(c.vulnerable(self.tick)&&dy>= -30.&&d<=range).then_some((i,d))}).collect();targets.sort_by(|a,b|{let priority=|i:usize,d:f32|d-if self.cars[i].lane==self.player_lane&&self.cars[i].pos>=self.pos{90.}else{0.};(priority(a.0,a.1)-self.blocked_count(self.cars[a.0].id) as f32*30.).total_cmp(&(priority(b.0,b.1)-self.blocked_count(self.cars[b.0].id) as f32*30.))});if targets.is_empty(){return false;}
 let first=targets[0].0;let anchor=self.cars[first].clone();let mut selected=vec![];
 if kind==7{let mut last=first;selected.push(first);while selected.len()<count{let c=&self.cars[last];let n=targets.iter().filter(|(i,_)|!selected.contains(i)&&combat::distance(self.cars[*i].x,self.cars[*i].pos,c.x,c.pos)<=140.).min_by(|(a,_),(b,_)|combat::distance(self.cars[*a].x,self.cars[*a].pos,c.x,c.pos).total_cmp(&combat::distance(self.cars[*b].x,self.cars[*b].pos,c.x,c.pos))).map(|(i,_)|*i);if let Some(i)=n{selected.push(i);last=i;}else{break;}}}else{for (i,_) in targets{let c=&self.cars[i];if kind==5&&((c.x-self.player_x)*82.).abs()>(c.pos-self.pos).max(30.)*0.9{continue;}if kind==6&&(c.x-anchor.x).abs()>0.35{continue;}selected.push(i);if selected.len()>=if kind==6{count.max(2)}else{count}{break;}}}
 if selected.is_empty(){return false;}for (n,i) in selected.into_iter().enumerate(){let c=&self.cars[i];let d=combat::distance(c.x,c.pos,self.player_x,self.pos);let amount=if kind==5{(damage as f32*(1.-0.45*(d/range).clamp(0.,1.))).round() as u32}else if kind==7{(damage as f32*0.85f32.powi(n as i32)).round() as u32}else{damage};
 if kind==8||kind==6{self.pending.push(Pending{id:c.id,fired:self.tick,due:self.tick+if kind==8{8}else{4},damage:amount,kind,range,source_x:self.player_x,source_pos:self.pos});}else{self.hit(i,amount,kind);}}
 self.message=if kind==8{"MISSILE IN FLIGHT"}else if kind==6{"RAIL CHARGED"}else{"VALID HIT / LIVE VIOLATION"}.into();true}
 fn hit(&mut self,i:usize,damage:u32,kind:u8){if !self.cars[i].vulnerable(self.tick){return;}let critical=self.roll(100)<self.crit_chance as u64;let c=&mut self.cars[i];let horn=self.tick<c.horn_until;let end=if horn{c.horn_until}else{c.until};let precision=end.saturating_sub(self.tick)<=6;let damage=if self.branch==Branch::Siege{damage.saturating_mul(125)/100}else{damage};let damage=if self.gear.contains(&Gear::HeavyCaliber)&&self.gear.contains(&Gear::SplitFire)&&kind==0{damage.saturating_mul(120)/100}else{damage};let amount=damage.saturating_mul(if critical{2}else{1});let dealt=c.hp.min(amount);c.hp=c.hp.saturating_sub(amount);let killed=c.hp==0;let id=c.id;let rank=c.rank;if critical{self.flow.criticals+=1;}self.hits.push(Hit{x:c.x,pos:c.pos,source_x:self.player_x,source_pos:self.pos,killed,kind,damage:dealt,critical});if killed{self.mark_release(id);self.flow.kill(self.tick,match rank{Rank::Normal=>0,Rank::Elite=>1,Rank::Boss=>2},horn,precision);if self.flow.combo%3==0{self.scrap+=1;}if self.gear_rank(Gear::Overclock)>0&&self.gear_rank(Gear::FastCapacitor)>0{self.energy=(self.energy+3).min(100);}if self.branch==Branch::Tempo{self.burst_ready=self.burst_ready.saturating_sub(4);self.rail_ready=self.rail_ready.saturating_sub(4);}}}
 fn select_vehicle(&mut self,v:Vehicle){let(w,a,s,m)=v.stats();self.vehicle=v;self.weapon=w;self.armor_factor=a;self.max_speed=s;self.magnet=m;}
 fn apply(&mut self,u:Upgrade){if u.gear().is_some_and(|g|!self.gear_allowed(g)){return;}let gear=match u{Upgrade::Damage=>{self.damage+=16;Gear::HeavyCaliber},Upgrade::Rate=>{self.rate=self.rate.saturating_sub(2).max(3);Gear::Overclock},Upgrade::Range=>{self.range+=65.;Gear::LongShot},Upgrade::Magnet=>{self.magnet+=48.;Gear::Magnet},Upgrade::Multishot=>{self.multishot=(self.multishot+1).min(3);Gear::SplitFire},Upgrade::Mobility=>{self.max_speed+=12.;Gear::Turbo},Upgrade::Armor=>{self.armor_factor=self.armor_factor.saturating_sub(15).max(40);Gear::Armor},Upgrade::Repair=>{self.integrity=(self.integrity+30).min(100);self.message=u.label().into();return;},Upgrade::HornAmp=>{self.horn_power+=8.;Gear::PressureValve},Upgrade::Capacitor=>{self.horn_cooldown=self.horn_cooldown.saturating_sub(15).max(45);Gear::FastCapacitor},Upgrade::Recharge=>{self.energy=100;self.message=u.label().into();return;},Upgrade::Score=>{self.flow.score+=200;self.message=u.label().into();return;},Upgrade::Critical=>{self.crit_chance=(self.crit_chance+10).min(50);self.message=u.label().into();return;},Upgrade::Branch(b)=>{if self.evolved&&self.branch==Branch::None&&b!=Branch::None{self.branch=b;self.message=b.name().into();}return;},Upgrade::Mastery=>{if self.evolved&&self.mastery<3{self.mastery=(self.mastery+1).min(3);self.flow.score+=300;self.message=format!("MASTERY {} / 3",self.mastery);}return;},Upgrade::Evolve=>{if self.evolution_ready(){self.evolved=true;self.flow.evolutions+=1;self.message=self.weapon_name().into();}return;},Upgrade::Weapon(w)=>{if self.weapon_allowed(w){self.weapon=w;}self.message=w.name().into();return;}};self.gear.push(gear);self.message=u.label().into();}
}
#[cfg(test)] mod tests{use super::*;
 fn isolated()->World{let mut w=World::new(4);w.cars.truncate(1);let c=&mut w.cars[0];c.can_misbehave=false;c.lane=1;c.x=1.;c.pos=70.;c.cruise=0.;w.next_spawn=u64::MAX;w.formation=Formation::Bottleneck;w.next_formation=u64::MAX;w}
 #[test] fn relief_moves_normal_cars_without_damage(){let mut w=isolated();w.formation=Formation::Relief;w.cars[0].cruise=9.;let hp=w.cars[0].hp;let pos=w.cars[0].pos;for _ in 0..60{w.step(Input{fire:true,..Default::default()});}assert!(w.cars[0].pos>pos);assert_eq!(w.cars[0].hp,hp);assert!(w.hits.is_empty());}
 #[test] fn normal_is_immune(){let mut w=isolated();let hp=w.cars[0].hp;for _ in 0..60{w.step(Input{fire:true,..Default::default()});}assert_eq!(hp,w.cars[0].hp);assert!(w.speed<1.);assert!(w.hits.is_empty());}
 #[test] fn expires_exactly(){let mut w=isolated();w.cars[0].behavior=Some(Behavior::Block);w.cars[0].until=1;let hp=w.cars[0].hp;w.step(Input{fire:true,..Default::default()});assert_eq!(w.cars[0].hp,hp);}
 #[test] fn valid_hit_and_salvage(){let mut w=isolated();w.cars[0].behavior=Some(Behavior::Block);w.cars[0].until=60;w.damage=100;w.step(Input{fire:true,..Default::default()});assert_eq!(w.destroyed,1);assert!(w.scrap>0);assert!(w.hits[0].killed);}
 #[test] fn pause_for_upgrade(){let mut w=isolated();w.scrap=3;w.step(Input::default());assert_eq!(w.choices.len(),3);let t=w.tick;w.step(Input::default());assert_eq!(w.tick,t);w.step(Input{choice:Some(1),..Default::default()});assert!(w.choices.is_empty());}
 #[test] fn horn_is_attackable_only_during_window(){let mut w=isolated();w.cars[0].horn_until=2;let hp=w.cars[0].hp;w.step(Input{fire:true,..Default::default()});assert!(w.cars[0].hp<hp);let hp=w.cars[0].hp;w.next_fire=0;w.step(Input{fire:true,..Default::default()});assert_eq!(w.cars[0].hp,hp);}
 #[test] fn player_horn_commits_and_retal_only_during_horn(){let mut w=isolated();w.step(Input{horn:true,..Default::default()});assert!(w.horn_until>w.tick);assert!(w.pressured);let end=w.horn_until;for _ in 0..30{w.step(Input{horn:true,..Default::default()});}assert_eq!(w.horn_until,end);assert!(w.integrity<100);let hp=w.integrity;for _ in 0..30{w.step(Input::default());}assert_eq!(w.integrity,hp);}
 #[test] fn special_attacks_cannot_hit_normal_car(){let mut w=isolated();let hp=w.cars[0].hp;w.step(Input{burst:true,rail:true,ultimate:true,flash:true,..Default::default()});assert_eq!(hp,w.cars[0].hp);assert_eq!(w.burst_ready,0);assert_eq!(w.rail_ready,0);assert_eq!(w.ultimate_ready,0);assert!(w.flash_until>w.tick);}
 #[test] fn rail_respects_window_and_cooldown(){let mut w=isolated();w.cars[0].horn_until=10;w.step(Input{rail:true,..Default::default()});assert_eq!(w.destroyed,1);assert!(w.rail_ready>w.tick);}
 #[test] fn ultimate_preserves_normal_traffic(){let mut w=isolated();let mut other=w.cars[0].clone();other.id=999;other.lane=0;other.x=0.;other.pos=90.;w.cars.push(other);let hp=w.cars[1].hp;w.cars[0].horn_until=10;w.step(Input{ultimate:true,..Default::default()});assert_eq!(w.destroyed,1);assert_eq!(w.cars.iter().find(|c|c.id==999).unwrap().hp,hp);assert_eq!(w.hits[0].kind,3);assert!(w.ultimate_ready>w.tick);}
 #[test] fn brake_stops_player(){let mut w=isolated();w.step(Input{throttle:-1,..Default::default()});assert_eq!(w.pos,0.);}
 #[test] fn every_weapon_preserves_normal_traffic(){for weapon in Weapon::ALL{let mut w=isolated();w.weapon=weapon;let hp=w.cars[0].hp;w.step(Input{fire:true,..Default::default()});assert_eq!(w.cars[0].hp,hp);}}
 #[test] fn vehicle_selection_only_before_start(){let mut w=isolated();w.step(Input{vehicle:Some(Vehicle::Artillery),..Default::default()});assert_eq!(w.weapon,Weapon::Railgun);w.step(Input{vehicle:Some(Vehicle::Engineer),..Default::default()});assert_eq!(w.vehicle,Vehicle::Artillery);}
 #[test] fn route_has_all_sectors(){for seed in 1..20{let w=World::new(seed);for sector in Sector::ALL{assert!(w.route.contains(&sector));}}}
 #[test] fn clear_road_needs_no_kill_quota(){let mut w=isolated();w.pos=649.;w.cars.clear();w.step(Input::default());assert_eq!(w.stage,2);assert_eq!(w.destroyed,0);assert_eq!(w.choices.len(),3);}
 #[test] fn final_gate_requires_boss(){let mut w=isolated();w.stage=5;w.pos=3250.;w.wave_kills=w.quota();w.boss_spawned=true;w.step(Input::default());assert!(!w.won);w.boss_defeated=true;w.step(Input::default());assert!(w.won);}
 #[test] fn boss_is_not_permanently_vulnerable(){let mut w=isolated();w.stage=3;w.pos=w.gate()-100.;w.cars.clear();w.step(Input::default());let boss=w.cars.iter().find(|c|c.rank==Rank::Boss).unwrap();assert!(!boss.vulnerable(w.tick));let id=boss.id;for _ in 0..30{w.step(Input::default());}let boss=w.cars.iter().find(|c|c.id==id).unwrap();assert!(boss.vulnerable(w.tick));}
 #[test] fn lawful_red_light_not_attackable(){let mut w=isolated();w.stage=2;w.pos=w.signal_line()-1.;w.cars[0].pos=w.signal_line()-0.5;let hp=w.cars[0].hp;w.step(Input{fire:true,..Default::default()});assert_eq!(hp,w.cars[0].hp);assert!(w.hits.is_empty());}
 #[test] fn evolution_cannot_bypass_immunity(){let mut w=isolated();w.level=3;w.gear.push(Gear::HeavyCaliber);w.apply(Upgrade::Evolve);assert!(w.evolved);let hp=w.cars[0].hp;w.step(Input{fire:true,..Default::default()});assert_eq!(hp,w.cars[0].hp);}
 #[test] fn missile_rechecks_window(){let mut w=isolated();w.weapon=Weapon::Missile;w.cars[0].horn_until=3;let hp=w.cars[0].hp;w.step(Input{fire:true,..Default::default()});assert!(!w.pending.is_empty());for _ in 0..10{w.step(Input::default());}assert_eq!(w.cars[0].hp,hp);}
 #[test] fn braking_cannot_stall_forever(){let mut w=isolated();w.tick=combat::TRIP_LIMIT-1;w.step(Input{throttle:-1,..Default::default()});assert!(w.ended&&!w.won);}
 #[test] fn chain_only_marks_followers(){let mut w=isolated();let root=w.cars[0].id;let mut follower=w.cars[0].clone();follower.id=99;follower.blocker=Some(root);follower.was_queued=true;w.cars.push(follower);let mut unrelated=w.cars[0].clone();unrelated.id=100;unrelated.was_queued=true;w.cars.push(unrelated);w.mark_release(root);assert!(w.cars[1].release_until>0);assert_eq!(w.cars[2].release_until,0);}
 #[test] fn director_never_grants_attack_permission(){let mut w=isolated();w.cars.clear();w.tick=239;w.next_formation=240;w.step(Input::default());assert!(w.cars.iter().all(|c|!c.vulnerable(w.tick)));}
 #[test] fn mastery_requires_evolution(){let mut w=isolated();w.apply(Upgrade::Mastery);assert_eq!(w.mastery,0);w.evolved=true;for _ in 0..5{w.apply(Upgrade::Mastery);}assert_eq!(w.mastery,3);}
 #[test] fn skills_share_energy(){let mut w=isolated();w.energy=0;w.cars[0].horn_until=20;w.step(Input{burst:true,rail:true,ultimate:true,..Default::default()});assert!(w.hits.is_empty());assert_eq!(w.energy,0);}
 #[test] fn branches_are_exclusive(){let mut w=isolated();w.apply(Upgrade::Branch(Branch::Siege));assert_eq!(w.branch,Branch::None);w.evolved=true;w.apply(Upgrade::Branch(Branch::Tempo));w.apply(Upgrade::Branch(Branch::Recovery));assert_eq!(w.branch,Branch::Tempo);}
 #[test] fn no_repeat_release_assignment(){let mut w=isolated();let root=w.cars[0].id;let mut c=w.cars[0].clone();c.id=999;c.blocker=Some(root);c.was_queued=true;w.cars.push(c);w.mark_release(root);w.mark_release(root);assert_eq!(w.releases.len(),1);assert_eq!(w.cars[1].release_event,w.releases[0].id);}
 #[test] fn deliberate_braking_spends_budget_but_red_does_not(){let mut w=isolated();w.cars.clear();w.step(Input{throttle:-1,..Default::default()});assert!(w.deliberate_wait>0.&&w.delay>0.);let mut r=isolated();r.stage=2;r.pos=r.signal_line()-1.;r.cars.clear();r.step(Input{throttle:-1,..Default::default()});assert_eq!(r.deliberate_wait,0.);}
 #[test] fn stationary_traffic_supply_is_finite(){let mut w=isolated();w.traffic_credit=0.;w.next_spawn=0;w.next_formation=1;for _ in 0..100{w.step(Input{throttle:-1,..Default::default()});}assert_eq!(w.cars.len(),1);assert_eq!(w.traffic_credit,0.);}
 #[test] fn six_slot_inventory_and_rank_caps(){let mut w=isolated();for u in [Upgrade::Damage,Upgrade::Rate,Upgrade::Range,Upgrade::Magnet,Upgrade::Multishot,Upgrade::Mobility,Upgrade::Armor]{w.apply(u);}assert_eq!(w.gear_slots().len(),6);assert_eq!(w.gear_rank(Gear::Armor),0);for _ in 0..8{w.apply(Upgrade::Damage);}assert_eq!(w.gear_rank(Gear::HeavyCaliber),3);w.offer_upgrades();assert_eq!(w.choices.len(),3);assert!(w.choices.iter().all(|u|u.gear().is_none_or(|g|w.gear_allowed(g))));}
 #[test] fn reroll_is_finite_and_paused(){let mut w=isolated();w.scrap=3;w.step(Input::default());let t=w.tick;w.step(Input{reroll:true,..Default::default()});assert_eq!(w.rerolls,0);assert_eq!(w.tick,t);assert_eq!(w.choices.len(),3);w.step(Input{reroll:true,..Default::default()});assert_eq!(w.rerolls,0);}
 #[test] fn reserve_evolution_slot(){let mut w=isolated();for u in [Upgrade::Rate,Upgrade::Range,Upgrade::Magnet,Upgrade::Multishot,Upgrade::Mobility,Upgrade::Armor]{w.apply(u);}assert_eq!(w.gear_slots().len(),5);w.apply(Upgrade::Damage);assert_eq!(w.gear_slots().len(),6);assert!(!w.weapon_allowed(Weapon::Missile));}
 #[test] fn deterministic(){let mut a=World::new(123);let mut b=a.clone();for _ in 0..500{let i=Input{fire:true,..Default::default()};a.step(i);b.step(i);}assert_eq!(a.pos,b.pos);assert_eq!(a.destroyed,b.destroyed);}
}
