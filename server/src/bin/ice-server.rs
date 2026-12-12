//! Rust authoritative 5v5 room server. Local/LAN transport; use a trusted TLS tunnel for remote access.
#[path="../ice_rank.rs"]mod ice_rank;
#[path="../agones_lifecycle.rs"]mod agones_lifecycle;
#[path="../ice_agent.rs"]mod ice_agent;
#[path="../metrics.rs"]mod metrics;
use ice_agent::{AgentBrain,Directive};
use hmac::{Hmac,Mac};
use jsonwebtoken::{decode,Algorithm,DecodingKey,Validation};
use sha2::Sha256;
use serde_json::{json,Value};
use std::{collections::BTreeMap,io::{self,BufRead,BufReader,Read,Write},net::{SocketAddr,TcpListener,TcpStream,UdpSocket},sync::{Arc,Mutex,atomic::{AtomicUsize,Ordering}},time::{Duration,Instant}};
use nemesis_core::{ice::{World,Role,Input},ice_net::{Request,Reply,VERSION,MAX_REQUEST,MAX_UDP_REQUEST,UdpInput,read_frame,write_frame}};
const WAIT:Duration=Duration::from_secs(12);
const RESUME:Duration=Duration::from_secs(90);
fn max_rooms()->usize{if std::env::var("DUCHE_SINGLE_MATCH").as_deref()==Ok("1"){1}else{32}}
#[derive(Default)]struct Seat{token:String,account:String,connected:bool,generation:u64,last:Option<Instant>,seq:u64,udp_seq:u64,udp_addr:Option<SocketAddr>,pending:Input}
#[derive(Clone,Copy)]struct ManualDirective{directive:Directive,expires_tick:u32}
struct Room{world:World,seats:[Seat;10],born:Instant,started:bool,ended:Option<Instant>,ranked:bool,rated:bool,match_id:Option<String>,agents:[AgentBrain;2],manual_directives:[Option<ManualDirective>;10]}
impl Room{fn new(seed:u64,ranked:bool)->Self{Self{world:World::new(seed,Role::Ares),seats:std::array::from_fn(|_|Seat::default()),born:Instant::now(),started:false,ended:None,ranked,rated:false,match_id:None,agents:std::array::from_fn(|_|AgentBrain::new()),manual_directives:[None;10]}}
 fn free(&self)->Option<usize>{[0,5,1,6,2,7,3,8,4,9].into_iter().find(|&i|self.seats[i].token.is_empty())}
 fn humans(&self)->usize{self.seats.iter().filter(|s|s.connected).count()}
 fn bot_slots(&self)->[bool;10]{let now=Instant::now();std::array::from_fn(|i|{let s=&self.seats[i];!(s.connected&&s.last.is_some_and(|t|now.duration_since(t)<Duration::from_secs(2)))})}
 fn team_bot_slots(&self,bot_slots:&[bool;10],team:usize)->[bool;10]{std::array::from_fn(|i|bot_slots[i]&&self.world.cars[i].team==team)}
 fn tick(&mut self){if !self.started{self.started=self.humans()==10||(!self.ranked&&self.born.elapsed()>=WAIT);if !self.started{return;}}if self.world.result.is_some(){if self.ended.is_none(){self.ended=Some(Instant::now());}return;}
 let bot_slots=self.bot_slots();for i in 0..10{if !bot_slots[i]{self.manual_directives[i]=None;}}for team in 0..2{let team_slots=self.team_bot_slots(&bot_slots,team);self.agents[team].update(&self.world,&team_slots,team);}
 let directives:[Option<Directive>;10]=std::array::from_fn(|i|if !bot_slots[i]{None}else{self.manual_directives[i].filter(|d|self.world.tick<d.expires_tick).map(|d|d.directive).or_else(||self.agents[self.world.cars[i].team].directive_for(i,self.world.tick))});
 let world=&self.world;let seats=&mut self.seats;let inputs=std::array::from_fn(|i|{if bot_slots[i]{if let Some(d)=directives[i]{world.bot_directed(i,d.plan,d.aggression,d.target)}else{world.bot(i)}}else{let s=&mut seats[i];let a=s.pending;s.pending=Input{drive:a.drive,aim:a.aim,..Default::default()};a}});self.world.step(inputs);}
}
struct Lobby{next:u64,rooms:BTreeMap<u64,Room>,book:ice_rank::Book,path:std::path::PathBuf}
type Shared=Arc<Mutex<Lobby>>;
fn random_token()->io::Result<String>{ice_rank::token()}
fn error(socket:&mut TcpStream,message:&str)->io::Result<()>{write_frame(socket,&Reply::Error{message:message.into()})}
#[derive(Clone,Debug,serde::Deserialize)]
struct JoinTicketClaims{sub:String,account_token:String,match_id:String,slot:usize,ranked:bool,exp:usize,iss:String,aud:String}
fn verify_join_ticket(ticket:&str)->io::Result<JoinTicketClaims>{
 let secret=std::env::var("DUCHE_JOIN_TICKET_SECRET").map_err(|_|io::Error::other("join ticket verification is not configured"))?;
 let mut validation=Validation::new(Algorithm::HS256);
 validation.set_issuer(&["duche-vercel-api"]);
 validation.set_audience(&["duche-game-server"]);
 let data=decode::<JoinTicketClaims>(ticket,&DecodingKey::from_secret(secret.as_bytes()),&validation).map_err(|e|io::Error::other(format!("invalid join ticket: {e}")))?;
 let claims=data.claims;
 if claims.sub.is_empty()||claims.account_token.len()!=64||!claims.account_token.bytes().all(|b|b.is_ascii_hexdigit())||claims.match_id.is_empty()||claims.slot>=10{
  return Err(io::Error::other("join ticket claims are invalid"));
 }
 Ok(claims)
}
fn notify_match_started(match_id:String){
 let (Some(url),Some(secret))=(std::env::var("DUCHE_MATCH_STARTED_WEBHOOK_URL").ok(),std::env::var("DUCHE_RESULT_WEBHOOK_SECRET").ok())else{return;};
 let body=serde_json::json!({"match_id":match_id}).to_string();
 let mut mac=Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key size");mac.update(body.as_bytes());
 let signature=mac.finalize().into_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>();
 std::thread::spawn(move||{
  let Ok(client)=reqwest::blocking::Client::builder().timeout(Duration::from_secs(5)).build()else{return;};
  for attempt in 0..3{
   match client.post(&url).header("content-type","application/json").header("x-duche-signature",format!("sha256={signature}")).body(body.clone()).send(){
    Ok(response) if response.status().is_success()=>return,
    Ok(response)=>eprintln!("match started webhook HTTP {}",response.status()),
    Err(error)=>eprintln!("match started webhook failed: {error}"),
   }
   std::thread::sleep(Duration::from_millis(500u64<<attempt));
  }
 });
}
fn notify_match_result(match_id:String,accounts:[String;10],result:nemesis_core::ice::Result){
 let (Some(url),Some(secret))=(std::env::var("DUCHE_RESULT_WEBHOOK_URL").ok(),std::env::var("DUCHE_RESULT_WEBHOOK_SECRET").ok())else{return;};
 let result=match result{nemesis_core::ice::Result::Blue=>"blue",nemesis_core::ice::Result::Red=>"red",nemesis_core::ice::Result::Draw=>"draw"};
 let body=serde_json::json!({"match_id":match_id,"account_hashes":accounts,"result":result}).to_string();
 let mut mac=Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key size");mac.update(body.as_bytes());
 let signature=mac.finalize().into_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>();
 std::thread::spawn(move||{
  let Ok(client)=reqwest::blocking::Client::builder().timeout(Duration::from_secs(8)).build()else{return;};
  for attempt in 0..5{
   match client.post(&url).header("content-type","application/json").header("x-duche-signature",format!("sha256={signature}")).body(body.clone()).send(){
    Ok(response) if response.status().is_success()=>return,
    Ok(response)=>eprintln!("match result webhook HTTP {}",response.status()),
    Err(error)=>eprintln!("match result webhook failed: {error}"),
   }
   std::thread::sleep(Duration::from_secs(1u64<<attempt));
  }
 });
}
fn join(l:&mut Lobby,role:Role,wanted:Option<u64>,resume:Option<String>,account:Option<String>,ranked:bool,match_id:Option<String>,preferred_slot:Option<usize>)->io::Result<(u64,usize,u64,String,Option<String>,nemesis_core::ice_net::Rating,bool)>{
 if let Some(token)=resume{let room=wanted.and_then(|id|l.rooms.get_mut(&id).map(|r|(id,r))).ok_or_else(||io::Error::other("room expired"))?;let(id,r)=room;if match_id.as_ref().is_some_and(|wanted|r.match_id.as_ref()!=Some(wanted)){return Err(io::Error::other("reconnect match ticket mismatch"));}let i=r.seats.iter().position(|s|s.token==token&&s.last.is_some_and(|t|t.elapsed()<=RESUME)).ok_or_else(||io::Error::other("invalid or expired reconnect token"))?;if preferred_slot.is_some_and(|slot|slot!=i){return Err(io::Error::other("reconnect slot ticket mismatch"));}let s=&mut r.seats[i];s.generation+=1;s.connected=true;s.last=Some(Instant::now());s.pending=Input::default();s.seq=0;s.udp_seq=0;s.udp_addr=None;r.manual_directives[i]=None;return Ok((id,i,s.generation,s.token.clone(),None,l.book.users[&s.account],r.ranked));}
 let(k,credential)=l.book.authenticate(account,&l.path)?;
 if l.rooms.values().any(|r|r.world.result.is_none()&&r.seats.iter().any(|s|s.account==k)){return Err(io::Error::other("account already in a room; reconnect instead"));}
 let points=l.book.users[&k].points;
 let compatible=|r:&Room|!r.started&&r.ranked==ranked&&r.free().is_some()&&match_id.as_ref().is_none_or(|wanted|r.match_id.as_ref().is_none_or(|existing|existing==wanted))&&(!ranked||r.seats.iter().filter(|s|!s.account.is_empty()).all(|s|(l.book.users[&s.account].points-points).abs()<=250));
 let id=if let Some(id)=wanted{if !l.rooms.get(&id).is_some_and(compatible){return Err(io::Error::other("room unavailable"));}id}else if let Some((&id,_))=l.rooms.iter().find(|(_,r)|compatible(r)){id}else{if l.rooms.len()>=max_rooms(){return Err(io::Error::other("server full"));}l.next+=1;let id=l.next;let seed=u64::from_str_radix(&random_token()?[..16],16).map_err(io::Error::other)?;l.rooms.insert(id,Room::new(seed,ranked));id};
 let r=l.rooms.get_mut(&id).unwrap();if let Some(match_id)=match_id{if r.match_id.as_ref().is_some_and(|existing|existing!=&match_id){return Err(io::Error::other("match id mismatch"));}r.match_id=Some(match_id);}let i=if let Some(slot)=preferred_slot{if slot>=10||!r.seats[slot].token.is_empty(){return Err(io::Error::other("assigned slot unavailable"));}slot}else{r.free().unwrap()};let token=random_token()?;r.world.cars[i].role=role;r.seats[i]=Seat{token:token.clone(),account:k,connected:true,generation:1,last:Some(Instant::now()),seq:0,udp_seq:0,udp_addr:None,pending:Input::default()};Ok((id,i,1,token,credential,l.book.users[&r.seats[i].account],ranked))
}
fn session(mut socket:TcpStream,lobby:Shared)->io::Result<()>{
 socket.set_nodelay(true)?;socket.set_read_timeout(Some(Duration::from_secs(5)))?;socket.set_write_timeout(Some(Duration::from_secs(5)))?;
 let mut reader=BufReader::new(socket.try_clone()?);let Some(frame)=read_frame(&mut reader,MAX_REQUEST)?else{return Ok(())};
 let Ok(Request::Join{version,role,room,resume,account,ranked,ticket})=serde_json::from_slice(&frame)else{return error(&mut socket,"expected Join")};if version!=VERSION{return error(&mut socket,"protocol version mismatch");}
 let claims=match ticket.as_deref(){Some(value)=>match verify_join_ticket(value){Ok(claims)=>Some(claims),Err(err)=>return error(&mut socket,&err.to_string())},None if std::env::var("DUCHE_REQUIRE_JOIN_TICKET").as_deref()==Ok("1")=>return error(&mut socket,"join ticket required"),None=>None};
 let account=claims.as_ref().map(|claims|claims.account_token.clone()).or(account);let match_id=claims.as_ref().map(|claims|claims.match_id.clone());let preferred_slot=claims.as_ref().map(|claims|claims.slot);let ranked=claims.as_ref().map(|claims|claims.ranked).unwrap_or(ranked);
 let joined=join(&mut lobby.lock().unwrap(),role,room,resume,account,ranked,match_id,preferred_slot);let(id,slot,generation,token,account,rating,ranked)=match joined{Ok(j)=>j,Err(e)=>return error(&mut socket,&e.to_string())};
 let outcome=(||->io::Result<()>{write_frame(&mut socket,&Reply::Joined{room:id,slot,token,account,rating,ranked})?;loop{
 let Some(frame)=read_frame(&mut reader,MAX_REQUEST)?else{return Ok(())};let req:Request=serde_json::from_slice(&frame).map_err(io::Error::other)?;let snapshot_only=matches!(&req,Request::Snapshot);
 let reply={let mut l=lobby.lock().unwrap();let Lobby{rooms,book,..}=&mut *l;let r=rooms.get_mut(&id).ok_or_else(||io::Error::other("room expired"))?;let s=&mut r.seats[slot];if s.generation!=generation{return Err(io::Error::other("session replaced"));}match req{
 Request::Input{seq,input}=>{if seq>s.seq{s.last=Some(Instant::now());if !input.drive.x.is_finite()||!input.drive.z.is_finite()||input.choice.is_some_and(|x|x>=3)||input.target.is_some_and(|x|x>=10){return Err(io::Error::other("invalid input"));}s.seq=seq;if !r.started||r.world.result.is_some(){s.pending=Input::default();}else{s.pending.drive=input.drive.cap(1.);s.pending.aim=input.aim.filter(|v|v.x.is_finite()&&v.z.is_finite()).map(|v|v.cap(1.));if let Some(swap)=input.swap.filter(|s|s.iter().all(|i|*i<6)){s.pending.swap=Some(swap);}if let Some(i)=input.forge.filter(|i|*i<6){s.pending.forge=Some(i);}if let Some(i)=input.fuse.filter(|i|*i<6){s.pending.fuse=Some(i);}s.pending.boost|=input.boost;// Legacy manual ram is not a legal online action in the three-skill ruleset.
 s.pending.ram=false;s.pending.shield|=input.shield;s.pending.tow|=input.tow;s.pending.tow_enemy|=input.tow_enemy;s.pending.repair|=input.repair;s.pending.nitro|=input.nitro;s.pending.ping|=input.ping;for i in 0..4{s.pending.extra[i]|=input.extra[i];}if input.tow||input.tow_enemy||input.extra[2]{s.pending.target=input.target;}if input.choice.is_some(){s.pending.choice=input.choice;}}}let ack=s.seq;let rating=book.users[&s.account];Reply::Snapshot{room:id,ack,humans:r.humans(),started:r.started,world:r.world.clone(),rating}},
 Request::Snapshot=>{let ack=s.udp_seq;let rating=book.users[&s.account];Reply::Snapshot{room:id,ack,humans:r.humans(),started:r.started,world:r.world.clone(),rating}},Request::Ping=>Reply::Pong,Request::Join{..}=>return Err(io::Error::other("already joined"))}};
 write_frame(&mut socket,&reply)?;std::thread::sleep(if snapshot_only{Duration::from_millis(15)}else{Duration::from_millis(30)});
 }})();if let Some(r)=lobby.lock().unwrap().rooms.get_mut(&id){let s=&mut r.seats[slot];if s.generation==generation{s.connected=false;s.pending=Input::default();s.last=Some(Instant::now());}}outcome
}


fn start_udp(lobby:Shared)->io::Result<String>{
 if std::env::var("DUCHE_ICE_UDP_ENABLED").as_deref()==Ok("0"){return Ok("DISABLED".into());}
 let agones_enabled=std::env::var("DUCHE_AGONES_ENABLED").as_deref()==Ok("1");
 let bind=std::env::var("DUCHE_ICE_UDP_BIND").unwrap_or_else(|_|if agones_enabled{"0.0.0.0:7412".into()}else{"127.0.0.1:7412".into()});
 let socket=UdpSocket::bind(&bind)?;
 socket.set_read_timeout(Some(Duration::from_millis(10)))?;
 let address=socket.local_addr()?;
 if !address.ip().is_loopback()&&!agones_enabled&&std::env::var("DUCHE_TRUSTED_NETWORK").as_deref()!=Ok("1"){
  return Err(io::Error::other("non-loopback UDP bind requires Agones or DUCHE_TRUSTED_NETWORK=1"));
 }
 std::thread::Builder::new().name("duche-udp-input".into()).spawn(move||{
  let mut buffer=[0u8;MAX_UDP_REQUEST+1];
  loop{
   let (length,source)=match socket.recv_from(&mut buffer){
    Ok(value)=>value,
    Err(error) if error.kind()==io::ErrorKind::WouldBlock||error.kind()==io::ErrorKind::TimedOut=>continue,
    Err(error)=>{eprintln!("UDP input listener stopped: {error}");break;}
   };
   if length==0||length>MAX_UDP_REQUEST{metrics::udp_rejected();continue;}
   let Ok(packet)=serde_json::from_slice::<UdpInput>(&buffer[..length])else{metrics::udp_rejected();continue;};
   if packet.version!=VERSION||packet.slot>=10||packet.seq==0{metrics::udp_rejected();continue;}
   let Ok(mut state)=lobby.lock()else{metrics::udp_rejected();continue;};
   let Some(room)=state.rooms.get_mut(&packet.room)else{metrics::udp_rejected();continue;};
   let Some(seat)=room.seats.get_mut(packet.slot)else{metrics::udp_rejected();continue;};
   if !seat.connected||seat.token.is_empty()||seat.token!=packet.token{metrics::udp_rejected();continue;}
   if seat.udp_addr.is_some_and(|bound|bound!=source)||packet.seq<=seat.udp_seq{metrics::udp_rejected();continue;}
   let input=packet.input;
   if !input.drive.x.is_finite()||!input.drive.z.is_finite()||input.choice.is_some_and(|value|value>=3)||input.target.is_some_and(|value|value>=10){metrics::udp_rejected();continue;}
   seat.udp_addr=Some(source);
   seat.udp_seq=packet.seq;
   metrics::udp_accepted();
   seat.last=Some(Instant::now());
   if !room.started||room.world.result.is_some(){seat.pending=Input::default();}
   else{
    seat.pending.drive=input.drive.cap(1.);
    seat.pending.aim=input.aim.filter(|value|value.x.is_finite()&&value.z.is_finite()).map(|value|value.cap(1.));
    if let Some(swap)=input.swap.filter(|values|values.iter().all(|value|*value<6)){seat.pending.swap=Some(swap);}
    if let Some(value)=input.forge.filter(|value|*value<6){seat.pending.forge=Some(value);}
    if let Some(value)=input.fuse.filter(|value|*value<6){seat.pending.fuse=Some(value);}
    seat.pending.boost|=input.boost;
    seat.pending.ram=false;
    seat.pending.shield|=input.shield;
    seat.pending.tow|=input.tow;
    seat.pending.tow_enemy|=input.tow_enemy;
    seat.pending.repair|=input.repair;
    seat.pending.nitro|=input.nitro;
    seat.pending.ping|=input.ping;
    for index in 0..4{seat.pending.extra[index]|=input.extra[index];}
    if input.tow||input.tow_enemy||input.extra[2]{seat.pending.target=input.target;}
    if input.choice.is_some(){seat.pending.choice=input.choice;}
   }
  }
 }).map_err(io::Error::other)?;
 Ok(address.to_string())
}

const MCP_MAX_BODY:usize=1_048_576;
const MCP_VERSION:&str="2025-03-26";
fn mcp_tools()->Value{json!({"tools":[
 {"name":"duche.list_rooms","description":"List active Ice Breakout rooms, scores, occupancy and match status. Returns only public match metadata.","inputSchema":{"type":"object","properties":{},"additionalProperties":false},"annotations":{"readOnlyHint":true}},
 {"name":"duche.observe_match","description":"Read the public state of one Ice Breakout match, including all vehicles, roles, equipment, cooldowns, arena geometry, score and AI-controllable seats. Does not expose account credentials or reconnect tokens.","inputSchema":{"type":"object","properties":{"room_id":{"type":"integer","minimum":1}},"required":["room_id"],"additionalProperties":false},"annotations":{"readOnlyHint":true}},
 {"name":"duche.get_agent_status","description":"Read server-side external Agent connection status and active directive expiry for one match.","inputSchema":{"type":"object","properties":{"room_id":{"type":"integer","minimum":1}},"required":["room_id"],"additionalProperties":false},"annotations":{"readOnlyHint":true}},
 {"name":"duche.submit_directives","description":"Submit short-lived strategic intents for AI-controlled seats only. Active human seats are rejected. Rust validates targets and executes legal actions and authoritative 60 Hz physics. Directives expire automatically.","inputSchema":{"type":"object","properties":{"room_id":{"type":"integer","minimum":1},"ttl_seconds":{"type":"integer","minimum":1,"maximum":30},"agents":{"type":"array","minItems":1,"maxItems":10,"items":{"type":"object","properties":{"slot":{"type":"integer","minimum":0,"maximum":9},"plan":{"type":"string","enum":["escape","intercept","attack","rescue","gather","adaptive","defend"]},"aggression":{"type":"number","minimum":0,"maximum":1},"target_slot":{"type":"integer","minimum":0,"maximum":9}},"required":["slot","plan","aggression"],"additionalProperties":false}}},"required":["room_id","agents"],"additionalProperties":false},"annotations":{"readOnlyHint":false,"destructiveHint":false}}
]})}
fn active_bot_slots(room:&Room)->[bool;10]{room.bot_slots()}
fn mcp_call(lobby:&Shared,name:&str,args:&Value)->Result<Value,String>{
 match name{
  "duche.list_rooms"=>{
   let l=lobby.lock().map_err(|_|"LOBBY LOCK POISONED")?;
   let rooms=l.rooms.iter().map(|(id,r)|{let bots=active_bot_slots(r);json!({"room_id":id,"started":r.started,"ranked":r.ranked,"tick":r.world.tick,"connected_humans":r.seats.iter().filter(|seat|seat.connected).count(),"ai_seats":bots.iter().filter(|b|**b).count(),"score":{"blue_outside":r.world.counts()[0],"red_outside":r.world.counts()[1]},"result":r.world.result})}).collect::<Vec<_>>();
   Ok(json!({"rooms":rooms}))
  },
  "duche.observe_match"=>{
   let id=args["room_id"].as_u64().ok_or("room_id must be a positive integer")?;
   let l=lobby.lock().map_err(|_|"LOBBY LOCK POISONED")?;
   let room=l.rooms.get(&id).ok_or("ROOM NOT FOUND")?;
   let bots=active_bot_slots(room);
   let mut state=ice_agent::observation(&room.world,&bots);
   state["room_id"]=json!(id);state["started"]=json!(room.started);state["ranked"]=json!(room.ranked);
   state["connected_humans"]=json!(room.seats.iter().filter(|seat|seat.connected).count());
   state["agent_status"]=json!([{"team":0,"status":room.agents[0].status()},{"team":1,"status":room.agents[1].status()}]);
   Ok(state)
  },
  "duche.get_agent_status"=>{
   let id=args["room_id"].as_u64().ok_or("room_id must be a positive integer")?;
   let l=lobby.lock().map_err(|_|"LOBBY LOCK POISONED")?;
   let room=l.rooms.get(&id).ok_or("ROOM NOT FOUND")?;
   let bots=active_bot_slots(room);
   let active=(0..10).filter(|&slot|bots[slot]).filter_map(|slot|room.manual_directives[slot].filter(|d|room.world.tick<d.expires_tick).map(|d|json!({"slot":slot,"plan":d.directive.plan,"aggression":d.directive.aggression,"target_slot":d.directive.target,"expires_tick":d.expires_tick}))).collect::<Vec<_>>();
   let provider_directives=(0..10).filter(|&slot|bots[slot]).filter_map(|slot|room.agents[room.world.cars[slot].team].directive_for(slot,room.world.tick).map(|d|json!({"slot":slot,"plan":d.plan,"team":room.world.cars[slot].team}))).collect::<Vec<_>>();
   Ok(json!({"room_id":id,"provider_directives":provider_directives,"provider_status":[{"team":0,"status":room.agents[0].status()},{"team":1,"status":room.agents[1].status()}],"ai_slots":(0..10).filter(|i|bots[*i]).collect::<Vec<_>>(),"manual_directives":active,"physics_rate_hz":60}))
  },
  "duche.submit_directives"=>{
   let id=args["room_id"].as_u64().ok_or("room_id must be a positive integer")?;
   let ttl=args.get("ttl_seconds").and_then(Value::as_u64).unwrap_or(10);
   if !(1..=30).contains(&ttl){return Err("ttl_seconds must be between 1 and 30".into());}
   let agents=args["agents"].as_array().ok_or("agents must be an array")?;
   if agents.is_empty()||agents.len()>10{return Err("agents must contain between 1 and 10 directives".into());}
   let mut l=lobby.lock().map_err(|_|"LOBBY LOCK POISONED")?;
   let room=l.rooms.get_mut(&id).ok_or("ROOM NOT FOUND")?;
   if !room.started||room.world.result.is_some(){return Err("MATCH IS NOT ACTIVE".into());}
   let bot_slots=active_bot_slots(room);let mut seen=[false;10];let mut parsed=Vec::new();
   for agent in agents{
    let slot=agent["slot"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v<10).ok_or("INVALID SLOT")?;
    if !bot_slots[slot]{return Err(format!("SLOT {slot} IS HUMAN-CONTROLLED OR UNAVAILABLE"));}
    if seen[slot]{return Err(format!("DUPLICATE SLOT {slot}"));}seen[slot]=true;
    let plan=agent["plan"].as_str().and_then(ice_agent::parse_plan).ok_or("INVALID PLAN")?;
    let aggression=agent["aggression"].as_f64().filter(|v|v.is_finite()&&(0.0..=1.0).contains(v)).ok_or("AGGRESSION MUST BE BETWEEN 0 AND 1")? as f32;
    let target=match agent.get("target_slot"){None|Some(Value::Null)=>None,Some(v)=>Some(v.as_u64().and_then(|n|usize::try_from(n).ok()).filter(|n|*n<10&&*n!=slot).ok_or("INVALID TARGET SLOT")?)};
    if let Some(target_slot)=target{
     let same_team=room.world.cars[target_slot].team==room.world.cars[slot].team;
     if matches!(plan,1|2|6)&&same_team{return Err(format!("PLAN REQUIRES AN ENEMY TARGET FOR SLOT {slot}"));}
     if plan==3&&!same_team{return Err(format!("RESCUE REQUIRES AN ALLY TARGET FOR SLOT {slot}"));}
    }
    parsed.push((slot,Directive{plan,aggression,target}));
   }
   let expires=room.world.tick.saturating_add((ttl as u32)*60);
   for(slot,directive)in &parsed{room.manual_directives[*slot]=Some(ManualDirective{directive:*directive,expires_tick:expires});}
   Ok(json!({"room_id":id,"accepted_slots":parsed.iter().map(|(slot,_)|*slot).collect::<Vec<_>>(),"expires_at_tick":expires,"ttl_seconds":ttl,"execution":"server_authoritative_rust","physics_rate_hz":60}))
  },
  _=>Err(format!("UNKNOWN TOOL: {name}"))
 }
}
fn mcp_rpc(request:&Value,lobby:&Shared)->Value{
 let id=request.get("id").cloned().unwrap_or(Value::Null);
 let method=request["method"].as_str().unwrap_or("");
 let result=match method{
  "initialize"=>Ok(json!({"protocolVersion":MCP_VERSION,"capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"duche-agent-bridge","version":"0.1.0"},"instructions":"Use duche.list_rooms, duche.observe_match and duche.submit_directives to participate as a tactical Agent. Only AI-controlled seats can be directed. Directives are short-lived strategic intents; Rust owns legal controls and 60 Hz physics."})),
  "ping"=>Ok(json!({})),
  "tools/list"=>Ok(mcp_tools()),
  "tools/call"=>{
   let name=request["params"]["name"].as_str().unwrap_or("");
   let args=request["params"].get("arguments").cloned().unwrap_or_else(||json!({}));
   match mcp_call(lobby,name,&args){
    Ok(value)=>Ok(json!({"content":[{"type":"text","text":value.to_string()}],"structuredContent":value,"isError":false})),
    Err(error)=>Ok(json!({"content":[{"type":"text","text":error}],"isError":true}))
   }
  },
  _=>Err((-32601,"METHOD NOT FOUND"))
 };
 match result{
  Ok(value)=>json!({"jsonrpc":"2.0","id":id,"result":value}),
  Err((code,message))=>json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
 }
}
fn write_http(socket:&mut TcpStream,status:&str,content_type:&str,body:&[u8])->io::Result<()>{
 write!(socket,"HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nMCP-Protocol-Version: {MCP_VERSION}\r\nConnection: close\r\n\r\n",body.len())?;
 socket.write_all(body)?;socket.flush()
}
fn mcp_session(mut socket:TcpStream,lobby:Shared,api_key:Option<Arc<String>>)->io::Result<()>{
 socket.set_read_timeout(Some(Duration::from_secs(5)))?;socket.set_write_timeout(Some(Duration::from_secs(5)))?;
 let mut reader=BufReader::new(socket.try_clone()?);let mut first=String::new();
 if reader.read_line(&mut first)?==0{return Ok(());}if first.len()>4096{return write_http(&mut socket,"431 Request Header Fields Too Large","text/plain",b"request line too large");}
 let mut parts=first.split_whitespace();let method=parts.next().unwrap_or("");let path=parts.next().unwrap_or("");
 let mut content_length=0usize;let mut authorization=String::new();let mut content_type=String::new();let mut header_bytes=first.len();
 loop{let mut line=String::new();let n=reader.read_line(&mut line)?;if n==0||line=="\r\n"{break;}header_bytes+=n;if header_bytes>16384{return write_http(&mut socket,"431 Request Header Fields Too Large","text/plain",b"headers too large");}
  if let Some((name,value))=line.split_once(':'){match name.trim().to_ascii_lowercase().as_str(){"content-length"=>content_length=value.trim().parse().unwrap_or(0),"authorization"=>authorization=value.trim().to_owned(),"content-type"=>content_type=value.trim().to_ascii_lowercase(),_=>{}}}
 }
 if method!="POST"||path!="/mcp"{return write_http(&mut socket,"404 Not Found","text/plain",b"use POST /mcp");}
 if api_key.as_ref().is_some_and(|key|authorization!=format!("Bearer {}",key.as_str())){return write_http(&mut socket,"401 Unauthorized","text/plain",b"invalid bearer token");}
 if !content_type.starts_with("application/json"){return write_http(&mut socket,"415 Unsupported Media Type","text/plain",b"application/json required");}
 if content_length==0||content_length>MCP_MAX_BODY{return write_http(&mut socket,"413 Payload Too Large","text/plain",b"invalid or oversized content length");}
 let mut body=vec![0u8;content_length];reader.read_exact(&mut body)?;
 let request:Value=match serde_json::from_slice(&body){Ok(v)=>v,Err(_)=>return write_http(&mut socket,"400 Bad Request","text/plain",b"invalid JSON")};
 let method=request["method"].as_str().unwrap_or("");
 if method.starts_with("notifications/"){return write_http(&mut socket,"202 Accepted","application/json",b"");}
 let response=mcp_rpc(&request,&lobby);let bytes=serde_json::to_vec(&response).map_err(io::Error::other)?;
 write_http(&mut socket,"200 OK","application/json",&bytes)
}
fn start_mcp(lobby:Shared)->io::Result<String>{
 if std::env::var("DUCHE_MCP_ENABLED").as_deref()==Ok("0"){return Ok("DISABLED".into());}
 let bind=std::env::var("DUCHE_MCP_BIND").unwrap_or_else(|_|"127.0.0.1:7412".into());
 let listener=TcpListener::bind(&bind)?;let address=listener.local_addr()?;
 let key=std::env::var("DUCHE_MCP_API_KEY").ok().filter(|v|!v.trim().is_empty()).map(Arc::new);
 if !address.ip().is_loopback()&&(key.is_none()||std::env::var("DUCHE_TRUSTED_NETWORK").as_deref()!=Ok("1")){return Err(io::Error::other("non-loopback MCP bind requires DUCHE_MCP_API_KEY and DUCHE_TRUSTED_NETWORK=1; prefer a TLS tunnel"));}
 let active=Arc::new(AtomicUsize::new(0));std::thread::Builder::new().name("duche-mcp-http".into()).spawn(move||{
  for incoming in listener.incoming(){let Ok(socket)=incoming else{continue;};if active.fetch_add(1,Ordering::AcqRel)>=64{active.fetch_sub(1,Ordering::AcqRel);continue;}
   let shared=lobby.clone();let key=key.clone();let count=active.clone();std::thread::spawn(move||{let _=mcp_session(socket,shared,key);count.fetch_sub(1,Ordering::AcqRel);});
  }
 }).map_err(io::Error::other)?;
 Ok(address.to_string())
}


#[cfg(test)]
mod agent_bridge_tests{
 use super::*;
 fn test_lobby()->Shared{Arc::new(Mutex::new(Lobby{next:0,rooms:BTreeMap::new(),book:ice_rank::Book::default(),path:std::path::PathBuf::new()}))}
 #[test]fn mcp_initialize_and_tool_catalog_are_advertised(){
  let lobby=test_lobby();
  let initialized=mcp_rpc(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}),&lobby);
  assert_eq!(initialized["result"]["protocolVersion"],MCP_VERSION);
  assert!(initialized["result"]["capabilities"]["tools"].is_object());
  let catalog=mcp_rpc(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),&lobby);
  let names=catalog["result"]["tools"].as_array().unwrap().iter().filter_map(|tool|tool["name"].as_str()).collect::<Vec<_>>();
  assert!(names.contains(&"duche.list_rooms"));
  assert!(names.contains(&"duche.observe_match"));
  assert!(names.contains(&"duche.get_agent_status"));
  assert!(names.contains(&"duche.submit_directives"));
 }
 #[test]fn mcp_directives_cannot_override_humans_and_expire(){
  let lobby=test_lobby();
  {
   let mut state=lobby.lock().unwrap();
   let mut room=Room::new(11,false);room.started=true;
   room.seats[0].connected=true;room.seats[0].last=Some(Instant::now());
   state.rooms.insert(7,room);
  }
  let human=json!({"room_id":7,"ttl_seconds":5,"agents":[{"slot":0,"plan":"attack","aggression":0.8,"target_slot":5}]});
  assert!(mcp_call(&lobby,"duche.submit_directives",&human).is_err());
  let bots=json!({"room_id":7,"ttl_seconds":5,"agents":[{"slot":1,"plan":"rescue","aggression":0.8,"target_slot":2}]});
  let accepted=mcp_call(&lobby,"duche.submit_directives",&bots).unwrap();
  assert_eq!(accepted["accepted_slots"],json!([1]));
  let state=lobby.lock().unwrap();let directive=state.rooms[&7].manual_directives[1].unwrap();
  assert_eq!(directive.directive.plan,3);
  assert_eq!(directive.expires_tick,300);
 }
 #[test]fn server_agent_masks_are_isolated_by_team(){let room=Room::new(17,false);let bots=room.bot_slots();for team in 0..2{let mask=room.team_bot_slots(&bots,team);assert_eq!(mask.iter().filter(|value|**value).count(),5);for slot in 0..10{if mask[slot]{assert_eq!(room.world.cars[slot].team,team);}else if room.world.cars[slot].team==team{assert!(!mask[slot]);}}}}
 #[test]fn server_tick_keeps_native_simulation_running_without_external_provider(){
  let mut room=Room::new(13,false);room.started=true;
  room.tick();
  assert_eq!(room.world.tick,1);
 }
}

fn main()->io::Result<()>{
 let agones_enabled=std::env::var("DUCHE_AGONES_ENABLED").as_deref()==Ok("1");let addr=std::env::args().nth(1).or_else(||std::env::var("DUCHE_ICE_BIND").ok()).unwrap_or_else(||if agones_enabled{"0.0.0.0:7411".into()}else{"127.0.0.1:7411".into()});let listener=TcpListener::bind(&addr)?;if !listener.local_addr()?.ip().is_loopback()&&!agones_enabled&&std::env::var("DUCHE_TRUSTED_NETWORK").as_deref()!=Ok("1"){return Err(io::Error::other("plain TCP is restricted to loopback; use a trusted tunnel"));}let path=std::env::var_os("DUCHE_RANK_DB").map(std::path::PathBuf::from).unwrap_or_else(||"duche-accounts.json".into());let book=ice_rank::Book::load(&path)?;let lobby=Arc::new(Mutex::new(Lobby{next:0,rooms:BTreeMap::new(),book,path}));match start_mcp(lobby.clone()){Ok(address)if address=="DISABLED"=>println!("MCP_AGENT_BRIDGE_DISABLED"),Ok(address)=>println!("MCP_AGENT_BRIDGE_LISTEN {address}/mcp"),Err(error)=>eprintln!("MCP_AGENT_BRIDGE_UNAVAILABLE {error}")};let match_finished=Arc::new(std::sync::atomic::AtomicBool::new(false));let sim=lobby.clone();let finished_for_sim=match_finished.clone();let server_started=Instant::now();std::thread::spawn(move||{let dt=Duration::from_nanos(16_666_667);let mut next=Instant::now();loop{next+=dt;let tick_started=Instant::now();{let mut l=sim.lock().unwrap();let Lobby{rooms,book,path,..}=&mut *l;for r in rooms.values_mut(){if !r.started{for s in &mut r.seats{if !s.connected&&s.last.is_some_and(|t|t.elapsed()>RESUME){*s=Seat::default();}}}let was_started=r.started;r.tick();if !was_started&&r.started{if let Some(match_id)=r.match_id.clone(){notify_match_started(match_id);}}if !r.rated{if let Some(result)=r.world.result{let ids=std::array::from_fn(|i|r.seats[i].account.clone());if r.ranked{if let Err(e)=book.settle(&ids,result,path){eprintln!("rank persistence failed: {e}");}}if let Some(match_id)=r.match_id.clone(){notify_match_result(match_id,ids,result);}r.rated=true;}}if r.world.result.is_some()&&std::env::var("DUCHE_SINGLE_MATCH").as_deref()==Ok("1"){finished_for_sim.store(true,Ordering::Release);}}if std::env::var("DUCHE_SINGLE_MATCH").as_deref()==Ok("1")&&rooms.is_empty()&&server_started.elapsed()>Duration::from_secs(600){finished_for_sim.store(true,Ordering::Release);}rooms.retain(|_,r|!r.ended.is_some_and(|t|t.elapsed()>RESUME)&&!(r.humans()==0&&r.born.elapsed()>Duration::from_secs(600)));metrics::set_active(rooms.len(),rooms.values().map(|room|room.humans()).sum());}let now=Instant::now();metrics::record_tick(tick_started.elapsed(),now>next);if next>now{std::thread::sleep(next-now);}else if now.duration_since(next)>dt*4{next=now;}}});println!("ICE_AUTHORITY_LISTEN {}",listener.local_addr()?);let udp_address=start_udp(lobby.clone())?;if udp_address=="DISABLED"{println!("ICE_UDP_AUTHORITY_DISABLED");}else{println!("ICE_UDP_AUTHORITY_LISTEN {udp_address}");}let metrics_address=metrics::start()?;if metrics_address=="DISABLED"{println!("DUCHE_METRICS_DISABLED");}else{println!("DUCHE_METRICS_LISTEN {metrics_address}");}agones_lifecycle::start(agones_enabled,match_finished)?;
 let active=Arc::new(AtomicUsize::new(0));for socket in listener.incoming(){let s=socket?;if active.fetch_add(1,Ordering::AcqRel)>=128{active.fetch_sub(1,Ordering::AcqRel);continue;}let l=lobby.clone();let count=active.clone();std::thread::spawn(move||{let _=session(s,l);count.fetch_sub(1,Ordering::AcqRel);});}Ok(())
}
