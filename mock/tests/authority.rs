//! Real process E2E: production authority + independent HTTP provider + TCP players + MCP.
use nemesis_core::{ice::{Input,Role,World,SAFE},ice_net::{Request,Reply,VERSION,MAX_REPLY,read_frame,write_frame}};
use serde_json::{json,Value};
use std::{io::{BufRead,BufReader},net::TcpStream,path::PathBuf,process::{Child,Command,Stdio},sync::mpsc::{self,Receiver},time::{Duration,Instant}};
struct Process { child:Child, lines:Receiver<String> }
impl Process {
 fn spawn(mut cmd:Command)->Self{
  let mut child=cmd.stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().expect("spawn service");
  let output=child.stdout.take().unwrap();let(tx,lines)=mpsc::channel();
  std::thread::spawn(move||{for line in BufReader::new(output).lines().map_while(Result::ok){if tx.send(line).is_err(){break;}}});
  Self{child,lines}
 }
 fn ready(&mut self,prefix:&str)->String{
  let deadline=Instant::now()+Duration::from_secs(15);
  loop{let line=self.lines.recv_timeout(deadline.saturating_duration_since(Instant::now())).unwrap_or_else(|e|panic!("waiting for {prefix}: {e}"));if let Some(addr)=line.strip_prefix(prefix){return addr.to_owned();}}
 }
}
impl Drop for Process{fn drop(&mut self){let _=self.child.kill();let _=self.child.wait();}}
struct Db(PathBuf);
impl Drop for Db{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
struct Player{socket:TcpStream,reader:BufReader<TcpStream>,room:u64,slot:usize,token:String,seq:u64}
impl Player{
 fn join(addr:&str,room:Option<u64>,resume:Option<String>)->Self{
  let mut socket=TcpStream::connect(addr).unwrap();socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
  let mut reader=BufReader::new(socket.try_clone().unwrap());
  write_frame(&mut socket,&Request::Join{version:VERSION,role:Role::Ares,room,resume,account:None,ranked:false,ticket:None}).unwrap();
  let r:Reply=serde_json::from_slice(&read_frame(&mut reader,MAX_REPLY).unwrap().unwrap()).unwrap();
  match r{Reply::Joined{room,slot,token,..}=>Self{socket,reader,room,slot,token,seq:0},_=>panic!("join failed")}
 }
 fn snapshot(&mut self)->(bool,World){self.command(Input::default())}
 fn command(&mut self,input:Input)->(bool,World){
  self.seq+=1;write_frame(&mut self.socket,&Request::Input{seq:self.seq,input}).unwrap();
  let r:Reply=serde_json::from_slice(&read_frame(&mut self.reader,MAX_REPLY).unwrap().unwrap()).unwrap();
  match r{Reply::Snapshot{room,ack,started,world,..}=>{
   assert_eq!(room,self.room);assert_eq!(ack,self.seq);assert_eq!(world.cars.len(),10);
   assert!(world.cars.iter().all(|c|c.p.x.is_finite()&&c.p.z.is_finite()&&c.energy.is_finite()&&(0.0..=1.0).contains(&c.drift_charge)&&c.outside==(c.p.len()>=SAFE)));
   (started,world)
  },_=>panic!("expected snapshot")}
 }
}
struct Api{client:reqwest::blocking::Client,mcp:String,mock:String}
impl Api{
 fn rpc(&self,method:&str,params:Value)->Value{self.client.post(&self.mcp).bearer_auth("test-only-mcp").json(&json!({"jsonrpc":"2.0","id":1,"method":method,"params":params})).send().unwrap().error_for_status().unwrap().json().unwrap()}
 fn call(&self,name:&str,args:Value)->Value{self.rpc("tools/call",json!({"name":name,"arguments":args}))["result"].clone()}
 fn state(&self,name:&str,room:u64)->Value{let r=self.call(name,json!({"room_id":room}));assert_eq!(r["isError"],false,"{r}");r["structuredContent"].clone()}
 fn mode(&self,mode:&str){self.client.post(format!("{}/control",self.mock)).json(&json!({"mode":mode})).send().unwrap().error_for_status().unwrap();}
 fn stats(&self)->Value{self.client.get(format!("{}/stats",self.mock)).send().unwrap().error_for_status().unwrap().json().unwrap()}
}
fn until(p:&mut Player,secs:u64,mut predicate:impl FnMut(bool,&World)->bool)->World{
 let deadline=Instant::now()+Duration::from_secs(secs);
 loop{let(started,w)=p.snapshot();if predicate(started,&w){return w;}assert!(Instant::now()<deadline,"condition timed out at tick {}",w.tick);std::thread::sleep(Duration::from_millis(100));}
}
fn has_status(v:&Value,needle:&str)->bool{v["provider_status"].as_array().unwrap().iter().all(|x|x["status"].as_str().unwrap_or("").contains(needle))}
#[test]
fn authority_provider_faults_recovery_and_mcp_seat_ownership(){
 let server=std::env::var_os("DUCHE_SERVER_BIN").expect("run scripts/e2e.sh");
 let mut mc=Command::new(env!("CARGO_BIN_EXE_duche-mock"));mc.arg("127.0.0.1:0");
 let mut mock=Process::spawn(mc);let mock_url=format!("http://{}",mock.ready("DUCHE_MOCK_LISTEN "));
 let dir=std::env::temp_dir().join(format!("duche-e2e-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
 std::fs::create_dir(&dir).unwrap();let db=Db(dir);
 let mut cmd=Command::new(server);cmd.arg("127.0.0.1:0").env_remove("MINIMAX_API_KEY").env_remove("MINIMAX_BASE_URL").env_remove("MINIMAX_MODEL").env_remove("DUCHE_AI_API_KEY")
  .env("DUCHE_AI_BASE_URL",format!("{mock_url}/v1")).env("DUCHE_AI_MODEL","duche-test-agent").env("DUCHE_AI_INTERVAL_SECS","3")
  .env("DUCHE_MCP_ENABLED","1").env("DUCHE_MCP_BIND","127.0.0.1:0").env("DUCHE_MCP_API_KEY","test-only-mcp").env("DUCHE_RANK_DB",db.0.join("accounts.json"));
 let mut authority=Process::spawn(cmd);let mcp=format!("http://{}",authority.ready("MCP_AGENT_BRIDGE_LISTEN "));let addr=authority.ready("ICE_AUTHORITY_LISTEN ");
 let api=Api{client:reqwest::blocking::Client::builder().no_proxy().timeout(Duration::from_secs(3)).build().unwrap(),mcp,mock:mock_url};
 let denied=api.client.post(&api.mcp).json(&json!({"jsonrpc":"2.0","id":1,"method":"ping"})).send().unwrap();assert_eq!(denied.status().as_u16(),401);
 assert_eq!(api.rpc("initialize",json!({"protocolVersion":"2025-03-26"}))["result"]["protocolVersion"],"2025-03-26");
 assert_eq!(api.rpc("tools/list",json!({}))["result"]["tools"].as_array().unwrap().len(),4);
 let mut human=Player::join(&addr,None,None);let room=human.room;let slot=human.slot;
 let second=Player::join(&addr,Some(room),None);let second_slot=second.slot;let resume=second.token.clone();drop(second);
 until(&mut human,20,|started,w|started&&w.tick>0);
 let online=until(&mut human,12,|_,_|{let s=api.state("duche.get_agent_status",room);has_status(&s,"SERVER AGENT ONLINE")&&s["provider_directives"].as_array().is_some_and(|x|x.len()==9)});
 let roster=api.state("duche.get_agent_status",room);for d in roster["provider_directives"].as_array().unwrap(){let n=d["slot"].as_u64().unwrap();assert_ne!(n,slot as u64);assert_eq!(d["team"].as_u64(),Some(n/5));}
 let rooms=api.call("duche.list_rooms",json!({}));assert_eq!(rooms["isError"],false);assert!(rooms["structuredContent"]["rooms"].as_array().unwrap().iter().any(|r|r["room_id"]==room));
 let ready=until(&mut human,8,|_,w|{let c=&w.cars[slot];c.stun==0&&c.cd[0]==0&&c.energy>=28.});
 human.command(Input{drive:ready.cars[slot].heading,boost:true,..Default::default()});
 until(&mut human,4,|_,w|w.cars[slot].cd[0]>0);
 human.command(Input{ram:true,..Default::default()});let (_,w)=human.snapshot();assert_eq!(w.cars[slot].ram_window,0);assert_eq!(w.cars[slot].cd[1],0);
 let obs=api.state("duche.observe_match",room);assert_eq!(obs["cars"].as_array().unwrap().len(),10);
 assert!(!obs["controllable_slots"].as_array().unwrap().contains(&json!(slot)));
 let public=obs.to_string();for secret in [&human.token,&resume]{assert!(!public.contains(secret.as_str()));}
 assert!(obs["cars"][0]["tactical_identity"].is_string());assert!(obs["cars"][0]["preferred_range"].as_f64().is_some());assert!(obs["cars"][0]["equipment"][1]["max_range"].as_f64().is_some());assert!(obs["cars"][0]["active_synergies"].is_array());assert!(obs["cars"][0]["active_synergies"].as_array().unwrap().iter().any(|x|x=="primer_amplifier"));assert!(obs["cars"][0].get("combo_mark").is_some());assert!(obs["projectiles"].is_array());
 assert!(api.stats()["requests"].as_array().unwrap().iter().all(|x|x.as_u64().unwrap()>0));
 let bad=api.call("duche.submit_directives",json!({"room_id":room,"agents":[{"slot":second_slot,"plan":"adaptive","aggression":0.5},{"slot":slot,"plan":"adaptive","aggression":0.5}]}));
 assert_eq!(bad["isError"],true);assert_eq!(api.state("duche.get_agent_status",room)["manual_directives"],json!([]));
 let accepted=api.call("duche.submit_directives",json!({"room_id":room,"ttl_seconds":1,"agents":[{"slot":second_slot,"plan":"adaptive","aggression":0.5}]}));
 assert_eq!(accepted["isError"],false);let expiry=accepted["structuredContent"]["expires_at_tick"].as_u64().unwrap() as u32;
 until(&mut human,5,|_,w|w.tick>=expiry&&api.state("duche.get_agent_status",room)["manual_directives"]==json!([]));
 let accepted=api.call("duche.submit_directives",json!({"room_id":room,"ttl_seconds":30,"agents":[{"slot":second_slot,"plan":"adaptive","aggression":0.5}]}));
 assert_eq!(accepted["isError"],false);
 let mut second=Player::join(&addr,Some(room),Some(resume));assert_eq!(second.slot,second_slot);second.snapshot();
 assert_eq!(api.state("duche.get_agent_status",room)["manual_directives"],json!([]));drop(second);
 until(&mut human,5,|_,_|{let s=api.state("duche.get_agent_status",room);s["ai_slots"].as_array().unwrap().contains(&json!(second_slot))&&s["manual_directives"]==json!([])});
 let mut last=online.tick;
 for(mode,needle)in [("duplicate","DUPLICATE"),("wrong-seat","NOT AN AI-CONTROLLED SEAT"),("malformed","INVALID AGENT JSON"),("rate-limit","HTTP 429"),("timeout","NETWORK/TIMEOUT")]{
  api.mode(mode);
  let failed=until(&mut human,30,|_,_|{let s=api.state("duche.get_agent_status",room);has_status(&s,needle)&&s["provider_directives"]==json!([])});
  assert!(failed.tick>last,"simulation stopped during provider fault");last=failed.tick;
  api.mode("valid");
  let recovered=until(&mut human,20,|_,_|{let s=api.state("duche.get_agent_status",room);has_status(&s,"SERVER AGENT ONLINE")&&s["provider_directives"].as_array().is_some_and(|x|x.len()==9)});
  assert!(recovered.tick>last);last=recovered.tick;println!("E2E_FAULT {mode} recovered tick={last}");
 }
 assert_eq!(api.stats()["invalid_requests"],0);println!("E2E_AUTHORITY_OK tick={last} provider_faults=5");
}
