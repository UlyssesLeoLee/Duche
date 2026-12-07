//! Real loopback clients exercise the same wire protocol as Bevy.
use std::{io::{self,BufReader},net::TcpStream,process::{Command,Child,Stdio},time::{Duration,Instant}};
use nemesis_core::{ice::{Role,Input,V},ice_net::{Request,Reply,VERSION,MAX_REPLY,read_frame,write_frame}};
struct Guard(Child);impl Drop for Guard{fn drop(&mut self){let _=self.0.kill();let _=self.0.wait();}}
struct Client{w:TcpStream,r:BufReader<TcpStream>,room:u64,slot:usize,token:String,seq:u64}
impl Client{fn connect(addr:&str,room:Option<u64>,resume:Option<String>)->io::Result<Self>{let mut w=TcpStream::connect(addr)?;w.set_read_timeout(Some(Duration::from_secs(6)))?;let mut r=BufReader::new(w.try_clone()?);write_frame(&mut w,&Request::Join{version:VERSION,role:Role::Titan,room,resume,account:None,ranked:false})?;let reply:Reply=serde_json::from_slice(&read_frame(&mut r,MAX_REPLY)?.unwrap()).map_err(io::Error::other)?;match reply{Reply::Joined{room,slot,token,..}=>Ok(Self{w,r,room,slot,token,seq:0}),_=>Err(io::Error::other("join rejected"))}}
 fn input(&mut self,input:Input)->Reply{self.seq+=1;write_frame(&mut self.w,&Request::Input{seq:self.seq,input}).unwrap();serde_json::from_slice(&read_frame(&mut self.r,MAX_REPLY).unwrap().unwrap()).unwrap()}}
#[test]fn ten_clients_shared_authority_reconnect_and_sequence(){
 let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap().to_string();drop(listener);
 let db=std::env::temp_dir().join(format!("duche-net-test-{}.json",std::process::id()));let _=std::fs::remove_file(&db);let _server=Guard(Command::new(env!("CARGO_BIN_EXE_ice-server")).arg(&addr).env("DUCHE_RANK_DB",&db).stdout(Stdio::null()).spawn().unwrap());let start=Instant::now();let first=loop{match Client::connect(&addr,None,None){Ok(c)=>break c,Err(e)=>{assert!(start.elapsed()<Duration::from_secs(5),"{e}");std::thread::sleep(Duration::from_millis(30));}}};
 let room=first.room;let mut clients=vec![first];for _ in 1..10{clients.push(Client::connect(&addr,Some(room),None).unwrap());}let mut slots:Vec<_>=clients.iter().map(|c|c.slot).collect();slots.sort();assert_eq!(slots,(0..10).collect::<Vec<_>>());
 let mut last=0;for c in &mut clients{match c.input(Input{drive:V::new(1.,0.),..Default::default()}){Reply::Snapshot{room:r,ack,humans,started,world,..}=>{assert_eq!(r,room);assert_eq!(ack,1);assert_eq!(humans,10);assert_eq!(world.cars.len(),10);if started{assert!(world.tick>=last);last=world.tick;}},_=>panic!("missing snapshot")}}
 assert!(last>0);let lost=clients.pop().unwrap();let token=lost.token.clone();let slot=lost.slot;drop(lost);let mut resumed=Client::connect(&addr,Some(room),Some(token)).unwrap();assert_eq!(resumed.slot,slot);assert!(matches!(resumed.input(Input::default()),Reply::Snapshot{ack:1,..}));
 assert!(Client::connect(&addr,Some(room),Some("invalid".into())).is_err());let other=Client::connect(&addr,None,None).unwrap();assert_ne!(other.room,room);
}
