//! Rust authoritative 5v5 room server. Local/LAN transport; use a trusted TLS tunnel for remote access.
use std::{collections::BTreeMap,io::{self,BufReader,Read},net::{TcpListener,TcpStream},sync::{Arc,Mutex,atomic::{AtomicUsize,Ordering}},time::{Duration,Instant}};
use nemesis_core::{ice::{World,Role,Input},ice_net::{Request,Reply,VERSION,MAX_REQUEST,read_frame,write_frame}};
const WAIT:Duration=Duration::from_secs(12);
const RESUME:Duration=Duration::from_secs(90);
const MAX_ROOMS:usize=32;
#[derive(Default)]struct Seat{token:String,connected:bool,generation:u64,last:Option<Instant>,seq:u64,pending:Input}
struct Room{world:World,seats:[Seat;10],born:Instant,started:bool,ended:Option<Instant>}
impl Room{fn new(seed:u64)->Self{Self{world:World::new(seed,Role::Ares),seats:std::array::from_fn(|_|Seat::default()),born:Instant::now(),started:false,ended:None}}
 fn free(&self)->Option<usize>{[0,5,1,6,2,7,3,8,4,9].into_iter().find(|&i|self.seats[i].token.is_empty())}
 fn humans(&self)->usize{self.seats.iter().filter(|s|s.connected).count()}
 fn tick(&mut self){if !self.started{self.started=self.humans()==10||self.born.elapsed()>=WAIT;if !self.started{return;}}if self.world.result.is_some(){if self.ended.is_none(){self.ended=Some(Instant::now());}return;}
 let now=Instant::now();let inputs=std::array::from_fn(|i|{let s=&mut self.seats[i];if s.connected&&s.last.is_some_and(|t|now.duration_since(t)<Duration::from_secs(2)){let a=s.pending;s.pending=Input{drive:a.drive,..Default::default()};a}else{self.world.bot(i)}});self.world.step(inputs);}
}
#[derive(Default)]struct Lobby{next:u64,rooms:BTreeMap<u64,Room>}
type Shared=Arc<Mutex<Lobby>>;
fn random_token()->io::Result<String>{let mut bytes=[0u8;32];std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;Ok(bytes.iter().map(|b|format!("{b:02x}")).collect())}
fn error(socket:&mut TcpStream,message:&str)->io::Result<()>{write_frame(socket,&Reply::Error{message:message.into()})}
fn join(l:&mut Lobby,role:Role,wanted:Option<u64>,resume:Option<String>)->io::Result<(u64,usize,u64,String)>{
 if let Some(token)=resume{let room=wanted.and_then(|id|l.rooms.get_mut(&id).map(|r|(id,r))).ok_or_else(||io::Error::other("room expired"))?;let(id,r)=room;let i=r.seats.iter().position(|s|s.token==token&&s.last.is_some_and(|t|t.elapsed()<=RESUME)).ok_or_else(||io::Error::other("invalid or expired reconnect token"))?;let s=&mut r.seats[i];s.generation+=1;s.connected=true;s.last=Some(Instant::now());s.pending=Input::default();s.seq=0;return Ok((id,i,s.generation,s.token.clone()));}
 let id=if let Some(id)=wanted{if !l.rooms.get(&id).is_some_and(|r|!r.started&&r.free().is_some()){return Err(io::Error::other("room unavailable"));}id}else if let Some((&id,_))=l.rooms.iter().find(|(_,r)|!r.started&&r.free().is_some()){id}else{if l.rooms.len()>=MAX_ROOMS{return Err(io::Error::other("server full"));}l.next+=1;let id=l.next;let seed=u64::from_str_radix(&random_token()?[..16],16).map_err(io::Error::other)?;l.rooms.insert(id,Room::new(seed));id};
 let r=l.rooms.get_mut(&id).unwrap();let i=r.free().unwrap();let token=random_token()?;r.world.cars[i].role=role;r.seats[i]=Seat{token:token.clone(),connected:true,generation:1,last:Some(Instant::now()),seq:0,pending:Input::default()};Ok((id,i,1,token))
}
fn session(mut socket:TcpStream,lobby:Shared)->io::Result<()>{
 socket.set_nodelay(true)?;socket.set_read_timeout(Some(Duration::from_secs(5)))?;socket.set_write_timeout(Some(Duration::from_secs(5)))?;
 let mut reader=BufReader::new(socket.try_clone()?);let Some(frame)=read_frame(&mut reader,MAX_REQUEST)?else{return Ok(())};
 let Ok(Request::Join{version,role,room,resume})=serde_json::from_slice(&frame)else{return error(&mut socket,"expected Join")};if version!=VERSION{return error(&mut socket,"protocol version mismatch");}
 let joined=join(&mut lobby.lock().unwrap(),role,room,resume);let(id,slot,generation,token)=match joined{Ok(j)=>j,Err(e)=>return error(&mut socket,&e.to_string())};
 let outcome=(||->io::Result<()>{write_frame(&mut socket,&Reply::Joined{room:id,slot,token})?;loop{
 let Some(frame)=read_frame(&mut reader,MAX_REQUEST)?else{return Ok(())};let req:Request=serde_json::from_slice(&frame).map_err(io::Error::other)?;
 let reply={let mut l=lobby.lock().unwrap();let r=l.rooms.get_mut(&id).ok_or_else(||io::Error::other("room expired"))?;let s=&mut r.seats[slot];if s.generation!=generation{return Err(io::Error::other("session replaced"));}s.last=Some(Instant::now());match req{
 Request::Input{seq,input}=>{if seq>s.seq{if !input.drive.x.is_finite()||!input.drive.z.is_finite()||input.choice.is_some_and(|x|x>=3)||input.target.is_some_and(|x|x>=10){return Err(io::Error::other("invalid input"));}s.seq=seq;s.pending.drive=input.drive.cap(1.);s.pending.boost|=input.boost;s.pending.ram|=input.ram;s.pending.shield|=input.shield;s.pending.tow|=input.tow;s.pending.tow_enemy|=input.tow_enemy;s.pending.repair|=input.repair;s.pending.nitro|=input.nitro;s.pending.ping|=input.ping;for i in 0..4{s.pending.extra[i]|=input.extra[i];}if input.tow||input.tow_enemy||input.extra[2]{s.pending.target=input.target;}if input.choice.is_some(){s.pending.choice=input.choice;}}Reply::Snapshot{room:id,ack:s.seq,humans:r.humans(),started:r.started,world:r.world.clone()}},
 Request::Ping=>Reply::Pong,Request::Join{..}=>return Err(io::Error::other("already joined"))}};
 write_frame(&mut socket,&reply)?;std::thread::sleep(Duration::from_millis(30));
 }})();if let Some(r)=lobby.lock().unwrap().rooms.get_mut(&id){let s=&mut r.seats[slot];if s.generation==generation{s.connected=false;s.pending=Input::default();s.last=Some(Instant::now());}}outcome
}
fn main()->io::Result<()>{
 let addr=std::env::args().nth(1).unwrap_or_else(||"127.0.0.1:7411".into());let listener=TcpListener::bind(&addr)?;let lobby=Arc::new(Mutex::new(Lobby::default()));let sim=lobby.clone();std::thread::spawn(move||{let dt=Duration::from_nanos(16_666_667);let mut next=Instant::now();loop{next+=dt;{let mut l=sim.lock().unwrap();for r in l.rooms.values_mut(){r.tick();}l.rooms.retain(|_,r|!r.ended.is_some_and(|t|t.elapsed()>RESUME)&&!(r.humans()==0&&r.born.elapsed()>Duration::from_secs(600)));}let now=Instant::now();if next>now{std::thread::sleep(next-now);}else if now.duration_since(next)>dt*4{next=now;}}});println!("ICE_AUTHORITY_LISTEN {}",listener.local_addr()?);
 let active=Arc::new(AtomicUsize::new(0));for socket in listener.incoming(){let s=socket?;if active.fetch_add(1,Ordering::AcqRel)>=128{active.fetch_sub(1,Ordering::AcqRel);continue;}let l=lobby.clone();let count=active.clone();std::thread::spawn(move||{let _=session(s,l);count.fetch_sub(1,Ordering::AcqRel);});}Ok(())
}
