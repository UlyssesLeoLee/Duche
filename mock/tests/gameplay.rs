//! Seeded full matches using the production simulation.
use nemesis_core::ice::{World,Role,Result,MATCH_LIMIT,SAFE};
#[test]
fn seeded_full_matches_are_deterministic_and_obey_objective(){
 for seed in [1u64,7,19,42]{
  let mut a=World::new(seed,Role::ALL[seed as usize%5]);let mut b=a.clone();
  while a.result.is_none()&&a.tick<MATCH_LIMIT{a.bot_step();b.bot_step();assert_eq!(a.tick,b.tick);assert_eq!(a.counts(),b.counts());assert_eq!(a.result,b.result);
   assert!(a.cars.iter().all(|c|c.p.x.is_finite()&&c.p.z.is_finite()&&c.outside==(c.p.len()>=SAFE)&&(0.0..=1.0).contains(&c.drift_charge)));}
  let counts=a.counts();match a.result.expect("must settle"){Result::Blue=>assert_eq!(counts[0],5),Result::Red=>assert_eq!(counts[1],5),Result::Draw=>assert!(counts==[5,5]||a.tick>=MATCH_LIMIT)}
  assert_eq!(serde_json::to_value(&a).unwrap(),serde_json::to_value(&b).unwrap());println!("E2E_GAMEPLAY seed={seed} ticks={} outcome={:?}",a.tick,a.result);
 }
}
