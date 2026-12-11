//! Provider-neutral external AI strategist. Remote calls choose team intent; Rust owns all legal 60 Hz controls and physics.
use std::{sync::{mpsc::{self,Receiver,SyncSender},Mutex},time::Duration};
use bevy::prelude::Resource;
use nemesis_core::ice::{self,World};
use serde_json::{json,Value};

#[derive(Clone,Copy,Debug)]
pub struct Directive{pub plan:u8,pub aggression:f32,pub target:Option<usize>}
impl Default for Directive{fn default()->Self{Self{plan:5,aggression:0.72,target:None}}}
struct Reply{directives:Option<[Directive;10]>,status:String}

#[derive(Resource)]
pub struct MiniMaxBrain{
 requests:Option<SyncSender<Value>>,
 replies:Mutex<Receiver<Reply>>,
 directives:[Directive;10],
 status:String,
 model:String,
 last_request_tick:u32,
 pending:bool,
}
impl MiniMaxBrain{
 pub fn new()->Self{
  let legacy_key=std::env::var("MINIMAX_API_KEY").ok().filter(|s|!s.trim().is_empty());
  let key=std::env::var("DUCHE_AI_API_KEY").ok().filter(|s|!s.trim().is_empty()).or_else(||legacy_key.clone());
  let base=std::env::var("DUCHE_AI_BASE_URL").ok().filter(|s|!s.trim().is_empty())
   .or_else(||std::env::var("MINIMAX_BASE_URL").ok().filter(|s|!s.trim().is_empty()))
   .or_else(||legacy_key.as_ref().map(|_|"https://api.minimax.io/v1".to_owned()));
  let model=std::env::var("DUCHE_AI_MODEL").ok().filter(|s|!s.trim().is_empty())
   .or_else(||std::env::var("MINIMAX_MODEL").ok().filter(|s|!s.trim().is_empty()))
   .unwrap_or_else(||if legacy_key.is_some(){"MiniMax-M3".into()}else{"custom-model".into()});
  let(reply_tx,reply_rx)=mpsc::channel();let(requests,worker_rx)=mpsc::sync_channel::<Value>(1);
  let mut status="LOCAL TEAM AI / EXTERNAL KEY NOT SET".to_owned();
  let has_key=key.is_some();let active=if let Some(base)=base{
   let key_for_thread=key.clone();let model_for_thread=model.clone();
   let spawned=std::thread::Builder::new().name("duche-external-ai".into()).spawn(move||{
    let client=reqwest::blocking::Client::builder().timeout(Duration::from_secs(8)).build();
    let Ok(client)=client else{let _=reply_tx.send(Reply{directives:None,status:"AI CLIENT INIT FAILED / LOCAL AI".into()});return;};
    while let Ok(observation)=worker_rx.recv(){
     let result=request(&client,&base,key_for_thread.as_deref(),&model_for_thread,observation);
     let reply=match result{Ok(d)=>Reply{directives:Some(d),status:format!("{} / ONLINE",model_for_thread)},Err(s)=>Reply{directives:None,status:format!("EXTERNAL AI {} / LOCAL AI",s)}};
     if reply_tx.send(reply).is_err(){break;}
    }
   });
   if spawned.is_ok(){status=format!("{} / CONNECTING",model);Some(requests)}else{status="AI WORKER START FAILED / LOCAL AI".into();None}
  }else{if has_key{status="AI BASE URL REQUIRED / LOCAL AI".into();}None};
  Self{requests:active,replies:Mutex::new(reply_rx),directives:[Directive::default();10],status,model,last_request_tick:0,pending:false}
 }
 pub fn directive(&self)->Directive{self.directives[5]}
 pub fn directive_for(&self,slot:usize)->Directive{self.directives.get(slot).copied().unwrap_or_default()}
 pub fn status(&self)->&str{&self.status}
 pub fn update(&mut self,world:&World){
  if world.tick<self.last_request_tick{self.last_request_tick=0;self.pending=false;}
  if let Ok(rx)=self.replies.lock(){while let Ok(reply)=rx.try_recv(){self.pending=false;if let Some(d)=reply.directives{self.directives=d;self.status=reply.status;}else{self.status=reply.status;}}}
  if self.requests.is_none(){return;}
  let interval=if world.duel{60*12}else{60*5};
  if self.pending||!(self.last_request_tick==0||world.tick.saturating_sub(self.last_request_tick)>=interval){return;}
  let state=observation(world);
  if let Some(tx)=&self.requests{if tx.try_send(state).is_ok(){self.pending=true;self.last_request_tick=world.tick.max(1);self.status=format!("{} / THINKING",self.model);}}
 }
}

fn car(c:&nemesis_core::ice::Racer,slot:usize)->Value{
 json!({"slot":slot,"team":c.team,"role":c.role.name(),
  "position":{"x":c.p.x,"z":c.p.z,"radius":c.p.len()},
  "velocity":{"x":c.v.x,"z":c.v.z,"speed":ice::surface_speed(c.p,c.v),"radial":c.v.dot(c.p.unit())},
  "heading":{"x":c.heading.x,"z":c.heading.z},"hp":c.hp,"energy":c.energy,
  "shield_ticks":c.shield,"stun_ticks":c.stun,"jam_ticks":c.jam_ticks,"outside":c.outside,
  "cooldowns":c.cd,"weapon":c.weapon.name(),"armor":c.armor.name(),
  "upgrades":c.upgrades,"upgrade_ranks":c.ranks,"drafting":c.drafting,"draft_ticks":c.draft_ticks,"drift_charge":c.drift_charge,"perfect_drifts":c.perfect_drifts,
  "preferred_range":c.deck.preferred_range(),"active_synergies":c.deck.active_synergies(),"combo_mark":c.deck.mark.map(|(slot,target,until)|json!({"slot":slot,"target":target,"expires_tick":until})),"equipment":c.deck.slots.iter().enumerate().map(|(i,s)|{let spec=c.deck.spec(i);json!({"slot":i,"card":s.card.name(),"rank":s.rank,"cooldown":s.cd,"min_range":spec.map(|x|x.min_range),"max_range":spec.map(|x|x.max_range),"optimal_range":spec.map(|x|x.optimal_range),"damage":spec.map(|x|x.damage),"flight":spec.map(|x|format!("{:?}",x.flight))})}).collect::<Vec<_>>()
 })
}
fn observation(w:&World)->Value{
 let orbs=w.orbs.iter().filter(|o|o.ready<=w.tick).map(|o|json!({"x":o.p.x,"z":o.p.z,"radius":o.p.len()})).collect::<Vec<_>>();
 if w.duel{
  let ai=&w.cars[5];let player=&w.cars[0];
  return json!({"mode":"ice_breakout_1v1","tick":w.tick,
   "rules":{"win":"be the only active car beyond the safety rim at the end of a physics tick","opponent_can_be_bumped_back_inside":true,"no_kill_win":true,"no_teleport":true},
   "arena":{"bowl_radius":ice::R,"bowl_depth":ice::H,"safe_radius":ice::SAFE,"outer_limit":ice::LIMIT,"ice_is_slippery":true},
   "self":car(ai,5),"opponent":car(player,0),"projectiles":w.projectiles.iter().map(|p|json!({"team":p.team,"weapon":p.card.name(),"flight":format!("{:?}",p.flight),"position":{"x":p.p.x,"z":p.p.z},"destination":{"x":p.destination.x,"z":p.destination.z},"target":p.target,"age_ticks":p.age,"remaining_ticks":p.ttl.saturating_sub(p.age),"windup_ticks":p.warmup,"arming_ticks":p.arming,"splash_radius":p.splash})).collect::<Vec<_>>(),"available_nearby_crystals":orbs,
   "relative":{"distance":(ai.p-player.p).len(),"radial_advantage":ai.p.len()-player.p.len(),"self_to_rim":ice::SAFE-ai.p.len(),"opponent_to_rim":ice::SAFE-player.p.len()}})
 }
 let counts=w.counts();
 json!({"mode":"ice_breakout_5v5","tick":w.tick,"remaining_ticks":ice::MATCH_LIMIT.saturating_sub(w.tick),
  "rules":{"win":"all five teammates must be outside the safety rim at the same time","knock_in_revokes_escape":true,"allied_push_can_help":true,"no_teleport":true,"physics_rate_hz":60},
  "arena":{"bowl_radius":ice::R,"bowl_depth":ice::H,"safe_radius":ice::SAFE,"outer_limit":ice::LIMIT,"ice_is_slippery":true},
  "score":{"blue_outside":counts[0],"red_outside":counts[1]},
  "cars":w.cars.iter().enumerate().map(|(i,c)|car(c,i)).collect::<Vec<_>>(),"projectiles":w.projectiles.iter().map(|p|json!({"team":p.team,"weapon":p.card.name(),"flight":format!("{:?}",p.flight),"position":{"x":p.p.x,"z":p.p.z},"destination":{"x":p.destination.x,"z":p.destination.z},"target":p.target,"age_ticks":p.age,"remaining_ticks":p.ttl.saturating_sub(p.age),"windup_ticks":p.warmup,"arming_ticks":p.arming,"splash_radius":p.splash})).collect::<Vec<_>>(),"available_crystals":orbs,
  "team_coordination":{"blue_roles":["player_or_human","support","interceptor","attacker","scavenger"],"red_roles":["support","interceptor","attacker","scavenger","flex"],"avoid_duplicate_crystal_routes":true,"reserve_rescue_capacity":true}})
}

fn parse_plan(value:&Value)->u8{
 match value.as_str().unwrap_or("adaptive").to_ascii_lowercase().as_str(){
  "escape"=>0,"intercept"=>1,"attack"=>2,"rescue"=>3,"gather"=>4,"adaptive"=>5,"defend"=>6,_=>5
 }
}
fn parse_directives(value:Value,duel:bool)->Result<[Directive;10],String>{
 let mut out=[Directive::default();10];
 if duel{
  out[5]=Directive{plan:parse_plan(&value["plan"]),aggression:value["aggression"].as_f64().unwrap_or(0.72).clamp(0.,1.)as f32,target:value["target_slot"].as_u64().map(|x|x as usize).filter(|x|*x<10&&*x!=5)};
  return Ok(out)
 }
 let agents=value["agents"].as_array().ok_or_else(||"MISSING AGENTS ARRAY".to_owned())?;
 let mut seen=[false;10];let mut accepted=0;
 for agent in agents{
  let Some(slot)=agent["slot"].as_u64().map(|x|x as usize).filter(|x|*x>0&&*x<10)else{continue;};
  if seen[slot]{continue;}seen[slot]=true;accepted+=1;
  let target=agent["target_slot"].as_u64().map(|x|x as usize).filter(|x|*x<10&&*x!=slot);
  out[slot]=Directive{plan:parse_plan(&agent["plan"]),aggression:agent["aggression"].as_f64().unwrap_or(0.65).clamp(0.,1.)as f32,target};
 }
 if accepted!=9{return Err(format!("INCOMPLETE AGENT DIRECTIVES {accepted}/9"));}
 Ok(out)
}
fn request(client:&reqwest::blocking::Client,base:&str,key:Option<&str>,model:&str,observation:Value)->Result<[Directive;10],String>{
 let duel=observation["mode"]=="ice_breakout_1v1";
 let system=if duel{
  "You are the tactical strategist for the red AI driver in a fair 1v1 ice-bowl car escape game. Analyze only supplied public state. Choose one short-horizon strategy for the local Rust minimax controller; do not output steering coordinates, code, prose or chain-of-thought. Valid plans: escape, intercept, attack, recover, orbit, adaptive. Return one JSON object with plan and aggression from 0 to 1. Never suggest cheating, teleporting, hidden information or physics changes."
 }else{
  "You are the tactical director for a 5v5 ice-bowl car combat game. Analyze only supplied public state. Return JSON with an agents array; each entry has slot (integer 1..9), plan (escape, intercept, attack, rescue, gather, adaptive, defend), aggression (0..1), and optional target_slot (0..9). Slot 0 is the human player and MUST NOT be controlled. Assign distinct complementary roles; do not send every car to the same crystal or target. Keep at least one capable rescuer when teammates are stranded, use role strengths, protect allies close to the rim, coordinate two interceptors only when the opposing team is near victory, and adapt to health, energy, slope, velocity, cooldowns, equipment and opponent momentum. Preserve and exploit active ordered synergies: Magnet/Harpoon/EMP setup into the next damage slot, Primer amplification, Relay range/cadence, Repair→Rescue extraction and Rescue→Repair sustain. Prefer a build whose combined effects fit the team escape or interception plan over isolated weapon DPS. Maintain each vehicle preferred weapon range: approach when outside maximum range, use lateral drift or kite when inside minimum range, and do not abandon the escape objective for a marginal firing angle. Treat projectile positions, travel ticks, wind-up, arming and splash radii as public threats. Dodge Mortar warning zones, break Rocket and Drone locks with smoke, punish Rail wind-up, and preserve Repair / Rescue lanes. Preserve a natural same-team draft when already aligned and useful; do not detour across the bowl to force a formation. Use controlled lateral slip to build drift charge, then align outward before spending a perfect slingshot. Choose strategic intents only; Rust performs legal steering, collision, cooldowns and physics at 60 Hz. Never request teleportation, hidden information, illegal controls or rule changes. Do not output chain-of-thought. Return only the JSON object."
 };
 let body=json!({"model":model,"temperature":0.12,"max_tokens":900,
  "messages":[{"role":"system","content":system},{"role":"user","content":observation.to_string()}]});
 let root=base.trim_end_matches('/');
 let endpoint=if root.ends_with("/chat/completions"){root.to_owned()}else{format!("{root}/chat/completions")};
 let builder=client.post(endpoint).json(&body);let builder=if let Some(key)=key.filter(|s|!s.trim().is_empty()){builder.bearer_auth(key)}else{builder};let response=builder.send().map_err(|_|"NETWORK/TIMEOUT".to_string())?;
 let status=response.status();if !status.is_success(){return Err(format!("HTTP {}",status.as_u16()));}
 let payload:Value=response.json().map_err(|_|"BAD RESPONSE".to_string())?;
 let content=payload["choices"][0]["message"]["content"].as_str().ok_or_else(||"EMPTY RESPONSE".to_string())?;
 let start=content.find('{').ok_or_else(||"INVALID JSON".to_string())?;let end=content.rfind('}').ok_or_else(||"INVALID JSON".to_string())?;
 let value:Value=serde_json::from_str(&content[start..=end]).map_err(|_|"INVALID JSON".to_string())?;
 parse_directives(value,duel)
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn public_observation_contains_only_two_active_racers_in_duel(){let w=World::new_duel(7,nemesis_core::ice::Role::Ares);let v=observation(&w);assert!(v.get("self").is_some()&&v.get("opponent").is_some());assert!(v.get("cars").is_none());assert_eq!(v["mode"],"ice_breakout_1v1");}
 #[test]fn team_observation_exposes_public_roster_and_win_condition(){let w=World::new(7,nemesis_core::ice::Role::Ares);let v=observation(&w);assert_eq!(v["mode"],"ice_breakout_5v5");assert_eq!(v["cars"].as_array().unwrap().len(),10);assert_eq!(v["rules"]["win"],"all five teammates must be outside the safety rim at the same time");}
 #[test]fn team_directives_accept_only_npc_slots_and_bound_values(){let mut agents=(1..=9).map(|slot|json!({"slot":slot,"plan":"adaptive","aggression":0.5})).collect::<Vec<_>>();agents[0]=json!({"slot":1,"plan":"rescue","aggression":1.7,"target_slot":2});agents[8]=json!({"slot":9,"plan":"intercept","aggression":-1.0,"target_slot":9});agents.push(json!({"slot":0,"plan":"attack","aggression":0.9}));agents.push(json!({"slot":99,"plan":"attack"}));agents.push(json!({"slot":1,"plan":"attack","aggression":0.2}));let d=parse_directives(json!({"agents":agents}),false).unwrap();assert_eq!(d[1].plan,3);assert_eq!(d[1].aggression,1.);assert_eq!(d[1].target,Some(2));assert_eq!(d[0].plan,5);assert_eq!(d[9].aggression,0.);assert_eq!(d[9].target,None);}
 #[test]fn malformed_or_empty_team_directives_fall_back(){assert!(parse_directives(json!({"agents":[{"slot":0,"plan":"attack"}]}),false).is_err());assert!(parse_directives(json!({"agents":[{"slot":1,"plan":"attack"}]}),false).is_err());}
 #[test]fn custom_openai_compatible_endpoint_works_without_bearer_key(){use std::{io::{BufRead,BufReader,Read,Write},net::TcpListener,thread};let listener=TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();let server=thread::spawn(move||{let(mut stream,_)=listener.accept().unwrap();let mut reader=BufReader::new(stream.try_clone().unwrap());let mut headers=String::new();let mut length=0usize;loop{let mut line=String::new();reader.read_line(&mut line).unwrap();if line=="\r\n"||line.is_empty(){break;}if line.to_ascii_lowercase().starts_with("content-length:"){length=line.split_once(":").unwrap().1.trim().parse().unwrap();}headers.push_str(&line);}let mut body=vec![0;length];reader.read_exact(&mut body).unwrap();assert!(!headers.to_ascii_lowercase().contains("authorization:"));let content=r#"{"agents":[{"slot":1,"plan":"rescue","aggression":0.8},{"slot":2,"plan":"intercept","aggression":0.7},{"slot":3,"plan":"attack","aggression":0.6},{"slot":4,"plan":"gather","aggression":0.5},{"slot":5,"plan":"escape","aggression":0.4},{"slot":6,"plan":"defend","aggression":0.7},{"slot":7,"plan":"adaptive","aggression":0.6},{"slot":8,"plan":"rescue","aggression":0.8},{"slot":9,"plan":"intercept","aggression":0.9}]}"#;let payload=serde_json::to_vec(&json!({"choices":[{"message":{"content":content}}]})).unwrap();write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",payload.len()).unwrap();stream.write_all(&payload).unwrap();});let client=reqwest::blocking::Client::builder().timeout(Duration::from_secs(2)).build().unwrap();let w=World::new(11,nemesis_core::ice::Role::Ares);let d=request(&client,&format!("http://{addr}/v1"),None,"mock-model",observation(&w)).unwrap();assert_eq!(d[1].plan,3);assert_eq!(d[6].plan,6);server.join().unwrap();}
 #[test]fn legacy_duel_strategy_remains_compatible(){let d=parse_directives(json!({"plan":"intercept","aggression":0.4}),true).unwrap();assert_eq!(d[5].plan,1);assert_eq!(d[5].aggression,0.4);}
}
