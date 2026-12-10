//! Deterministic 1v1 duel audit. The local minimax controller is exercised without an API key.
use nemesis_core::ice::{World,Input,Role,Result};
use std::{fs,path::Path};

fn play(seed:u64,seconds:u32)->World{
 let mut w=World::new_duel(seed,Role::ALL[(seed as usize-1)%Role::ALL.len()]);
 let mut ai=Input::default();let mut next=0u32;
 for _ in 0..seconds*60{
  if w.result.is_some(){break;}
  if w.tick>=next{ai=w.bot_duel(5,0.62);next=w.tick+12;}
  let mut inputs=[Input::default();10];inputs[0]=w.bot(0);inputs[5]=ai;w.step(inputs);
 }
 w
}
fn main(){
 let mut wins=[0u32;3];
 for seed in 1..=8{
  let w=play(seed,30);
  match w.result{Some(Result::Blue)=>wins[0]+=1,Some(Result::Red)=>wins[1]+=1,Some(Result::Draw)=>wins[2]+=1,None=>{}}
  assert!(w.cars[0].p.x.is_finite()&&w.cars[0].p.z.is_finite()&&w.cars[5].p.x.is_finite()&&w.cars[5].p.z.is_finite());
  assert_eq!(w.counts().len(),2);
  assert!(w.cars.iter().enumerate().filter(|(i,_)|*i%5!=0).all(|(_,c)|c.stun>0),"inactive duel roster must remain inert");
  println!("ICE_DUEL seed={seed} tick={} counts={:?} result={:?} collisions={} weapon_hits={}",w.tick,w.counts(),w.result,w.collisions,w.weapon_hits);
 }
 let state=play(37,40);
 fs::create_dir_all("screenshots").unwrap();
 fs::write(Path::new("screenshots/ice-duel-state.json"),serde_json::to_vec(&state).unwrap()).unwrap();
 println!("ICE_DUEL_CASES=8 blue={} red={} draw={} state_tick={} active_cars=2",wins[0],wins[1],wins[2],state.tick);
}
