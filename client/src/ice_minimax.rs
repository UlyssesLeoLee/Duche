//! Optional MiniMax strategic layer. All frame-rate control and physics stay local in Rust.
use std::{sync::mpsc::{self,Receiver,SyncSender},sync::Mutex,time::Duration};
use bevy::prelude::Resource;
use nemesis_core::ice::{self,World};
use serde_json::{json,Value};

#[derive(Clone,Copy,Debug)]
pub struct Directive{pub plan:u8,pub aggression:f32}
impl Default for Directive{fn default()->Self{Self{plan:5,aggression:0.58}}}
struct Reply{directive:Option<Directive>,status:String}

#[derive(Resource)]
pub struct MiniMaxBrain{
 requests:Option<SyncSender<Value>>,
 replies:Mutex<Receiver<Reply>>,
 directive:Directive,
 status:String,
 model:String,
 last_request_tick:u32,
 pending:bool,
}

impl MiniMaxBrain{
 pub fn new()->Self{
  let (reply_tx,reply_rx)=mpsc::channel();
  let key=std::env::var("MINIMAX_API_KEY").ok().filter(|s|!s.trim().is_empty());
  let model=std::env::var("MINIMAX_MODEL").unwrap_or_else(|_|"MiniMax-M3".into());
  let base=std::env::var("MINIMAX_BASE_URL").unwrap_or_else(|_|"https://api.minimax.io/v1".into());
  let (requests,worker_rx)=mpsc::sync_channel::<Value>(1);
  let active=if let Some(key)=key{
   let model_for_thread=model.clone();
   let spawned=std::thread::Builder::new().name("duche-minimax".into()).spawn(move||{
    let client=reqwest::blocking::Client::builder().timeout(Duration::from_secs(8)).build();
    let Ok(client)=client else{let _=reply_tx.send(Reply{directive:None,status:"MINIMAX INIT FAILED / LOCAL AI".into()});return;};
    while let Ok(observation)=worker_rx.recv(){
     let result=request(&client,&base,&key,&model_for_thread,observation);
     let reply=match result{Ok(d)=>Reply{directive:Some(d),status:format!("{} / ONLINE",model_for_thread)},Err(s)=>Reply{directive:None,status:format!("MINIMAX {} / LOCAL AI",s)}};
     if reply_tx.send(reply).is_err(){break;}
    }
   });
   if spawned.is_ok(){Some(requests)}else{None}
  }else{None};
  Self{requests:active,replies:Mutex::new(reply_rx),directive:Directive::default(),status:if std::env::var("MINIMAX_API_KEY").is_ok(){"MINIMAX INIT FAILED / LOCAL AI".into()}else{"LOCAL MINIMAX / KEY NOT SET".into()},model,last_request_tick:0,pending:false}
 }
 pub fn directive(&self)->Directive{self.directive}
 pub fn status(&self)->&str{&self.status}
 pub fn update(&mut self,world:&World){
  if !world.duel{return;}
  if world.tick<self.last_request_tick{self.last_request_tick=0;self.pending=false;}
  if let Ok(rx)=self.replies.lock(){while let Ok(reply)=rx.try_recv(){self.pending=false;if let Some(d)=reply.directive{self.directive=d;self.status=reply.status;}else{self.status=reply.status;}}}
  if self.requests.is_none(){return;}
  if self.pending||!(self.last_request_tick==0||world.tick.saturating_sub(self.last_request_tick)>=60*12){return;}
  let observation=observation(world);
  if let Some(tx)=&self.requests{if tx.try_send(observation).is_ok(){self.pending=true;self.last_request_tick=world.tick.max(1);self.status=format!("{} / THINKING",self.model);}}
 }
}

fn car(c:&nemesis_core::ice::Racer)->Value{
 json!({
  "role":c.role.name(),"position":{"x":c.p.x,"z":c.p.z,"radius":c.p.len()},
  "velocity":{"x":c.v.x,"z":c.v.z,"speed":ice::surface_speed(c.p,c.v),"radial":c.v.dot(c.p.unit())},
  "heading":{"x":c.heading.x,"z":c.heading.z},"hp":c.hp,"energy":c.energy,
  "shield_ticks":c.shield,"stun_ticks":c.stun,"outside":c.outside,
  "cooldowns":c.cd,"weapon":c.weapon.name(),"armor":c.armor.name(),
  "upgrades":c.upgrades,"upgrade_ranks":c.ranks,
  "equipment":c.deck.slots.iter().map(|s|json!({"card":s.card.name(),"rank":s.rank,"cooldown":s.cd})).collect::<Vec<_>>()
 })
}
fn observation(w:&World)->Value{
 let ai=&w.cars[5];let player=&w.cars[0];
 let orbs=w.orbs.iter().filter(|o|o.ready<=w.tick).filter(|o|(o.p-ai.p).len()<24.).take(8).map(|o|json!({"x":o.p.x,"z":o.p.z,"distance":(o.p-ai.p).len()})).collect::<Vec<_>>();
 json!({
  "mode":"ice_breakout_1v1","tick":w.tick,"rules":{"win":"be the only active car beyond the safety rim at the end of a physics tick","opponent_can_be_bumped_back_inside":true,"no_kill_win":true,"no_teleport":true},
  "arena":{"bowl_radius":ice::R,"bowl_depth":ice::H,"safe_radius":ice::SAFE,"outer_limit":ice::LIMIT,"ice_is_slippery":true},
  "self":car(ai),"opponent":car(player),"available_nearby_crystals":orbs,
  "relative":{"distance":(ai.p-player.p).len(),"radial_advantage":ai.p.len()-player.p.len(),"self_to_rim":ice::SAFE-ai.p.len(),"opponent_to_rim":ice::SAFE-player.p.len()}
 })
}

fn request(client:&reqwest::blocking::Client,base:&str,key:&str,model:&str,observation:Value)->Result<Directive,String>{
 let mut body=json!({
  "model":model,"temperature":0.15,"max_completion_tokens":512,
  "messages":[
   {"role":"system","content":"You are the tactical strategist for the red AI driver in a fair 1v1 ice-bowl car escape game. Analyze only the supplied public state. Choose one short-horizon strategy for the local Rust minimax controller; do not output steering coordinates, code, prose, or chain-of-thought. Valid plans: escape (prioritize safe outward momentum), intercept (cut off the opponent's escape line), attack (use legal collision/tow pressure to push the opponent inward), recover (stabilize after a bad slide or damage), orbit (use a controlled tangent route and preserve options), adaptive (balanced). Return exactly one JSON object: {\"plan\":\"adaptive\",\"aggression\":0.0}. aggression must be between 0 and 1. Never suggest cheating, teleporting, hidden information, or physics changes."},
   {"role":"user","content":observation.to_string()}
  ]
 });
 if model.to_ascii_lowercase().contains("3.1-flash"){body["reasoning_effort"]=json!("low");}else{body["thinking"]=json!({"type":"disabled"});}
 let endpoint=format!("{}/chat/completions",base.trim_end_matches('/'));
 let response=client.post(endpoint).bearer_auth(key).json(&body).send().map_err(|_|"NETWORK/TIMEOUT".to_string())?;
 let status=response.status();if !status.is_success(){return Err(format!("HTTP {}",status.as_u16()));}
 let payload:Value=response.json().map_err(|_|"BAD RESPONSE".to_string())?;
 let content=payload["choices"][0]["message"]["content"].as_str().ok_or_else(||"EMPTY RESPONSE".to_string())?;
 let start=content.find('{').ok_or_else(||"INVALID JSON".to_string())?;let end=content.rfind('}').ok_or_else(||"INVALID JSON".to_string())?;
 let value:Value=serde_json::from_str(&content[start..=end]).map_err(|_|"INVALID JSON".to_string())?;
 let plan=match value["plan"].as_str().unwrap_or("adaptive").to_ascii_lowercase().as_str(){"escape"=>0,"intercept"=>1,"attack"=>2,"recover"=>3,"orbit"=>4,_=>5};
 let aggression=value["aggression"].as_f64().unwrap_or(0.58).clamp(0.,1.)as f32;
 Ok(Directive{plan,aggression})
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn public_observation_contains_only_the_two_active_racers(){let w=World::new_duel(7,nemesis_core::ice::Role::Ares);let v=observation(&w);assert!(v.get("self").is_some()&&v.get("opponent").is_some());assert!(v.get("cars").is_none());assert_eq!(v["mode"],"ice_breakout_1v1");}
 #[test]fn plan_and_aggression_are_bounded(){let d=Directive::default();assert_eq!(d.plan,5);assert!((0.0..=1.0).contains(&d.aggression));}
}
