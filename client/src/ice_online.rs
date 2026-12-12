//! Blocking TCP lives on a worker, never in the Bevy render/fixed-update thread.
use std::{io::{self,BufReader},net::{TcpStream,ToSocketAddrs},sync::{Arc,Mutex},time::Duration};
use bevy::prelude::Resource;
use nemesis_core::{ice::{Input,Role,World,Result as Outcome},ice_net::{Request,Reply,VERSION,MAX_REPLY,read_frame,write_frame}};
#[derive(Default)]struct Exchange{input:Input,snapshot:Option<World>,status:String,room:Option<u64>,humans:usize,started:bool,rematch:bool,rating:i32,ranked:bool}
#[derive(Resource)]pub struct Network{shared:Arc<Mutex<Exchange>>}
impl Network{
 pub fn launch(addr:String,role:Role,ranked:bool)->Self{let shared=Arc::new(Mutex::new(Exchange::default()));let copy=shared.clone();std::thread::spawn(move||worker(addr,role,ranked,copy));Self{shared}}
 pub fn exchange(&self,input:Input)->Option<World>{let mut x=self.shared.lock().unwrap();let p=&mut x.input;p.drive=input.drive;p.aim=input.aim;if input.swap.is_some(){p.swap=input.swap;}if input.forge.is_some(){p.forge=input.forge;}if input.fuse.is_some(){p.fuse=input.fuse;}p.boost|=input.boost;p.ram|=input.ram;p.shield|=input.shield;p.tow|=input.tow;p.tow_enemy|=input.tow_enemy;p.repair|=input.repair;p.nitro|=input.nitro;p.ping|=input.ping;for i in 0..4{p.extra[i]|=input.extra[i];}if input.tow||input.tow_enemy||input.extra[2]{p.target=input.target;}if input.choice.is_some(){p.choice=input.choice;}x.snapshot.take()}
 pub fn rematch(&self){let mut x=self.shared.lock().unwrap();x.rematch=true;x.snapshot=None;x.status="REMATCHING".into();}
 pub fn status(&self)->String{let x=self.shared.lock().unwrap();format!("{} {} | {} /10 | MMR {}",if x.ranked{"RANK"}else{"CASUAL"},x.status,x.humans,x.rating)}
}
fn seat_order(slot:usize)->Vec<usize>{let team=slot/5;let mut order=vec![slot];order.extend((team*5..team*5+5).filter(|&i|i!=slot));order.extend((1-team)*5..(1-team)*5+5);order}
fn local_view(mut w:World,slot:usize)->World{
 // Keep local HUD/render assumption (self=0, friendly team=0) without modifying authority.
 let team=slot/5;let order=seat_order(slot);
 let mut inverse=[0;10];for (i,&j)in order.iter().enumerate(){inverse[j]=i;}
 w.cars=order.into_iter().map(|i|{let mut c=w.cars[i].clone();c.team=if c.team==team{0}else{1};c.ally_touch=c.ally_touch.map(|(j,t)|(inverse[j],t));c.enemy_touch=c.enemy_touch.map(|(j,t)|(inverse[j],t));c.deck.last_target=c.deck.last_target.map(|j|inverse[j]);c.deck.mark=c.deck.mark.map(|(k,j,t)|(k,inverse[j],t));c}).collect();if team==1{w.result=match w.result{Some(Outcome::Blue)=>Some(Outcome::Red),Some(Outcome::Red)=>Some(Outcome::Blue),x=>x};}w
}
fn worker(addr:String,role:Role,ranked:bool,shared:Arc<Mutex<Exchange>>){let mut resume:Option<(u64,String)>=None;let join_ticket=std::env::args().find_map(|arg|arg.strip_prefix("--join-ticket=").map(str::to_owned));let filename=std::env::var_os("DUCHE_ICE_ACCOUNT_FILE").map(std::path::PathBuf::from);let mut account=filename.as_ref().and_then(|p|std::fs::read_to_string(p).ok()).map(|s|s.trim().to_owned()).filter(|s|!s.is_empty());loop{
 {let mut x=shared.lock().unwrap();x.status=if resume.is_some(){"RECONNECTING"}else{"CONNECTING"}.into();x.input=Input::default();}
 let result=(||->io::Result<()>{let address=addr.to_socket_addrs()?.next().ok_or_else(||io::Error::other("invalid address"))?;let mut w=TcpStream::connect_timeout(&address,Duration::from_secs(3))?;w.set_read_timeout(Some(Duration::from_secs(5)))?;w.set_write_timeout(Some(Duration::from_secs(5)))?;w.set_nodelay(true)?;let mut r=BufReader::new(w.try_clone()?);
 write_frame(&mut w,&Request::Join{version:VERSION,role,room:resume.as_ref().map(|x|x.0),resume:resume.as_ref().map(|x|x.1.clone()),account:account.clone(),ranked,ticket:join_ticket.clone()})?;
 let msg:Reply=serde_json::from_slice(&read_frame(&mut r,MAX_REPLY)?.ok_or_else(||io::Error::other("no join reply"))?).map_err(io::Error::other)?;
 let(room,slot,token)=match msg{Reply::Joined{room,slot,token,account:issued,rating,ranked}=>{if let Some(t)=issued{if let Some(path)=&filename{use std::io::Write;let mut options=std::fs::OpenOptions::new();options.write(true).create_new(true);#[cfg(unix)]{use std::os::unix::fs::OpenOptionsExt;options.mode(0o600);}let mut file=options.open(path)?;file.write_all(t.as_bytes())?;file.sync_all()?;}account=Some(t);}let mut x=shared.lock().unwrap();x.rating=rating.points;x.ranked=ranked;(room,slot,token)},Reply::Error{message}=>{shared.lock().unwrap().status=message.clone();return Err(io::Error::new(io::ErrorKind::PermissionDenied,message));},_=>return Err(io::Error::other("invalid join reply"))};
 if slot>=10{return Err(io::Error::other("invalid slot"));}resume=Some((room,token));let mut seq=0u64;loop{let (mut input,rematch)={let mut x=shared.lock().unwrap();let i=x.input;x.input=Input{drive:i.drive,..Default::default()};let rematch=x.rematch;x.rematch=false;(i,rematch)};if rematch{resume=None;return Ok(());}input.target=input.target.and_then(|i|seat_order(slot).get(i).copied());seq+=1;write_frame(&mut w,&Request::Input{seq,input})?;
 let msg:Reply=serde_json::from_slice(&read_frame(&mut r,MAX_REPLY)?.ok_or_else(||io::Error::other("server disconnected"))?).map_err(io::Error::other)?;
 match msg{Reply::Snapshot{room:r,ack,humans,started,world,rating} if r==room&&ack==seq&&world.cars.len()==10=>{let mut x=shared.lock().unwrap();x.room=Some(room);x.humans=humans;x.started=started;x.rating=rating.points;x.status=if started{"ONLINE"}else{"MATCHING"}.into();x.snapshot=Some(local_view(world,slot));},_=>return Err(io::Error::other("invalid snapshot"))}
 std::thread::sleep(Duration::from_millis(15));}
 })();if let Err(e)=result{shared.lock().unwrap().status=format!("OFFLINE: {e}");if e.kind()==io::ErrorKind::PermissionDenied{return;}}std::thread::sleep(Duration::from_secs(1));
}}
