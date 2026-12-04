use nemesis_core::{World,Input,Upgrade,Rank,catalog::{Vehicle,Weapon},director::{Difficulty,Formation}};
use std::{collections::BTreeMap,path::Path};
fn main(){
 let dir=std::env::args().nth(1).unwrap_or_else(||"screenshots/states".into());std::fs::create_dir_all(&dir).unwrap();
 for seed in 1..=60 {let mut s=World::new(seed);let mut states=BTreeMap::<String,World>::new();
 for _ in 0..18000{
 let lane=s.player_lane;let front=s.cars.iter().filter(|c|c.lane==lane&&c.pos>=s.pos).map(|c|c.pos-s.pos).fold(f32::INFINITY,f32::min);
 let mut delta=0;if front<100.&&!s.checkpoint{let mut best=s.lane_pressure(lane);for l in [lane-1,lane+1]{if !(0..3).contains(&l){continue;}let load=s.lane_pressure(l);if load<best&&!s.cars.iter().any(|c|c.lane==l&&(c.pos-s.pos).abs()<60.){delta=l-lane;best=load;}}}
 let choice=s.choices.iter().position(|u|matches!(u,Upgrade::Evolve|Upgrade::Mastery)).or_else(||s.choices.iter().position(|u|*u==s.synergy_upgrade())).or(Some(0));
 s.step(Input{lane_delta:delta,fire:true,burst:s.cars.iter().filter(|c|c.vulnerable(s.tick)).count()>=2,rail:s.has_target(s.range),ultimate:s.checkpoint||s.energy>=90&&s.cars.iter().filter(|c|c.vulnerable(s.tick)).count()>=3,horn:front<75.&&s.delay>4.,flash:front<125.,choice,vehicle:Some(Vehicle::Vanguard),difficulty:Some(Difficulty::Standard),..Default::default()});
 if s.choices.is_empty()&&s.tick.saturating_sub(s.wave_started)>=35{states.entry(format!("sector-{}",s.stage)).or_insert_with(||s.clone());}
 if s.hits.iter().any(|h|h.killed)&&s.choices.is_empty(){states.entry("combat".into()).or_insert_with(||s.clone());}
 if !s.choices.is_empty()&&!s.ended{states.entry("upgrade".into()).or_insert_with(||s.clone());if s.vehicle_upgrade_pending(){states.entry("vehicle-upgrade".into()).or_insert_with(||s.clone());}else{states.entry("weapon-upgrade".into()).or_insert_with(||s.clone());}}if s.chassis.evolved&&s.choices.is_empty(){states.entry("vehicle-evolution".into()).or_insert_with(||s.clone());}if s.chassis.evolved&&s.evolved&&s.choices.is_empty(){states.entry("dual-evolution".into()).or_insert_with(||s.clone());}
 if s.evolved&&s.choices.is_empty(){states.entry("evolution".into()).or_insert_with(||s.clone());}
 if s.cars.iter().any(|c|c.rank==Rank::Boss&&c.vulnerable(s.tick)&&(c.pos-s.pos).abs()<220.)&&s.choices.is_empty(){states.entry("boss".into()).or_insert_with(||s.clone());}
 if s.ended{if s.won{states.insert("result".into(),s.clone());}break;}
 }
 let required=["sector-1","sector-2","sector-3","sector-4","sector-5","combat","upgrade","evolution","boss","result","vehicle-upgrade","weapon-upgrade","vehicle-evolution","dual-evolution"];
 if required.iter().all(|k|states.contains_key(*k)){for (name,st) in &states{std::fs::write(Path::new(&dir).join(format!("{name}.json")),serde_json::to_vec(st).unwrap()).unwrap();println!("REVIEW {name} seed={} tick={} sector={} weapon={} hits={} won={}",st.seed,st.tick,st.sector().name(),st.weapon_name(),st.hits.len(),st.won);}println!("REVIEW_COUNT={}",states.len());weapon_fixtures(&dir);return;}
 }
 panic!("no actual run met full review coverage");
}

// Isolated real-simulation fixtures, explicitly distinct from full-run snapshots.
fn weapon_fixtures(dir:&str){for (weapon,kind) in [(Weapon::Cannon,0),(Weapon::Autocannon,4),(Weapon::Shotgun,5),(Weapon::Railgun,6),(Weapon::Arc,7),(Weapon::Missile,8)]{let mut w=World::new(37);w.tick=1;w.weapon=weapon;w.next_formation=u64::MAX;w.formation=Formation::Bottleneck;w.traffic_credit=0.;w.max_speed=0.;w.damage=100;w.crit_chance=0;w.cars.truncate(3);for (i,c) in w.cars.iter_mut().enumerate(){c.lane=1;c.x=1.;c.pos=60.+i as f32*54.;c.speed=0.;c.cruise=0.;c.hp=48;c.max_hp=48;c.horn_until=200;c.can_misbehave=false;c.horn_next=u64::MAX;c.next=u64::MAX;}for _ in 0..60{w.step(Input{fire:true,choice:Some(0),..Default::default()});if w.hits.iter().any(|h|h.kind==kind){let name=format!("weapon-{}",weapon.name().to_lowercase());std::fs::write(Path::new(dir).join(format!("{name}.json")),serde_json::to_vec(&w).unwrap()).unwrap();println!("WEAPON_FIXTURE {name} tick={} hits={}",w.tick,w.hits.len());break;}}assert!(w.hits.iter().any(|h|h.kind==kind),"weapon fixture missing {:?}",weapon);}}
