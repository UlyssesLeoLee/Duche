use nemesis_core::ice::{World,Role,Result,SAFE};
use std::{collections::BTreeMap,fs,path::Path};
fn main(){
 let mut wins=[0;3];let mut unresolved=0;let mut rescue=0;let mut pushes=0;let mut pushed_out=0;let mut knocked_in=0;let mut items=0;let mut hits=0;let mut forged=0;let mut fused=0;let mut linked=0;let mut supported=0;let mut drafted_ticks=0u64;let mut perfect_drifts=0u64;let mut builds=std::collections::BTreeSet::new();let mut durations=Vec::new();let mut best=BTreeMap::<String,World>::new();let mut best_score=0;
 for seed in 1..=50{let mut w=World::new(seed,Role::ALL[seed as usize%5]);let mut shots=BTreeMap::new();
 for _ in 0..60*360{
  w.bot_step();assert!(w.cars.iter().all(|c|c.p.x.is_finite()&&c.p.z.is_finite()&&c.energy>=0.&&c.drift_charge.is_finite()&&(0.0..=1.0).contains(&c.drift_charge)));
  if w.tick==120{shots.insert("opening".to_string(),w.clone());}
  if w.tick>=60*50&&w.result.is_none(){shots.entry("contest".to_string()).or_insert_with(||w.clone());}
  if w.tick>=60*118&&w.result.is_none(){shots.entry("perimeter".to_string()).or_insert_with(||w.clone());}
  if !shots.contains_key("boost")&&w.cars.iter().any(|c|c.cd[0]>310&&c.v.len()>4.){shots.insert("boost".to_string(),w.clone());}
  if !shots.contains_key("drift")&&w.cars.iter().any(|c|c.perfect_drift_until>w.tick){shots.insert("drift".to_string(),w.clone());}
  if !shots.contains_key("impact")&&w.cars.iter().any(|c|c.last_hit>0&&w.tick.saturating_sub(c.last_hit)<24){shots.insert("impact".to_string(),w.clone());}
  if !w.cars[0].choices.is_empty()&&w.result.is_none(){shots.entry("upgrade".to_string()).or_insert_with(||w.clone());}
  if w.rescues>0&&w.result.is_none()&&w.counts().iter().sum::<usize>()>0{shots.entry("rescue".to_string()).or_insert_with(||w.clone());}
  if w.result.is_some(){shots.insert("result".to_string(),w.clone());break;}
 }
 let n=w.counts();match w.result{Some(Result::Blue)=>{assert_eq!(n[0],5);wins[0]+=1;},Some(Result::Red)=>{assert_eq!(n[1],5);wins[1]+=1;},Some(Result::Draw)=>{assert!(n==[5,5]||w.tick>=nemesis_core::ice::MATCH_LIMIT);wins[2]+=1;},None=>{unresolved+=1;shots.insert("late".to_string(),w.clone());}};
 assert!(w.cars.iter().all(|c|c.outside==(c.p.len()>=SAFE)));rescue+=w.rescues;pushes+=w.friendly_pushes;pushed_out+=w.push_outs;knocked_in+=w.knock_ins;items+=w.items_used;hits+=w.weapon_hits;for c in &w.cars{forged+=c.deck.forged;fused+=c.deck.fused;linked+=c.deck.linked;supported+=c.deck.supported;drafted_ticks+=c.draft_ticks as u64;perfect_drifts+=c.perfect_drifts as u64;builds.insert(c.deck.slots.iter().map(|s|format!("{}:{}",s.card.name(),s.rank)).collect::<Vec<_>>().join("/"));}durations.push(w.tick/60);
 let score=shots.len()*100+if shots.contains_key("drift"){500}else{0}+if shots.contains_key("result"){50}else{0};if score>best_score{best=shots;best_score=score;}
 println!("ICE seed={seed} ticks={} counts={n:?} result={:?} rescues={} pushes={} upgrades={}",w.tick,w.result,w.rescues,w.friendly_pushes,w.cars.iter().map(|c|c.upgrades).sum::<u32>());
 }
 println!("ICE_DECK forged={forged} fused={fused} linked={linked} supported={supported} builds={}",builds.len());println!("ICE_MASTERY drafted_ticks={drafted_ticks} perfect_drifts={perfect_drifts}");println!("ICE_MOBA pushed_out={pushed_out} knocked_in={knocked_in} items={items} weapon_hits={hits}");durations.sort_unstable();println!("ICE_CASES=50 blue={} red={} draw={} unresolved={unresolved} rescues={rescue} pushes={pushes}",wins[0],wins[1],wins[2]);println!("ICE_DURATION min={} median={} max={}",durations[0],durations[25],durations[49]);
 fs::create_dir_all("screenshots/ice-states").unwrap();for (name,w) in &best{fs::write(Path::new("screenshots/ice-states").join(format!("{name}.json")),serde_json::to_vec(w).unwrap()).unwrap();println!("ICE_REPLAY {name} seed={} tick={} counts={:?} result={:?}",w.seed,w.tick,w.counts(),w.result);}
}
