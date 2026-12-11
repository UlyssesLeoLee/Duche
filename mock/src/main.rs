//! Independent loopback-only OpenAI-compatible fault injection service.
use serde_json::{json, Value};
use std::{io::{self, BufRead, BufReader, Read, Write}, net::{TcpListener,TcpStream}, sync::{Arc,Mutex}, time::Duration};
#[derive(Default)]
struct State { mode:String, requests:[u64;2], invalid_requests:u64 }
type Shared=Arc<Mutex<State>>;
fn reply(s:&mut TcpStream, code:&str, value:Value)->io::Result<()> {
    let b=serde_json::to_vec(&value).map_err(io::Error::other)?;
    write!(s,"HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",b.len())?;
    s.write_all(&b)
}
fn handle(mut s:TcpStream, state:Shared)->io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(3)))?;
    s.set_write_timeout(Some(Duration::from_secs(3)))?;
    let mut reader=BufReader::new(s.try_clone()?);
    let mut line=String::new();reader.read_line(&mut line)?;
    let request=line.trim().to_owned();let mut len=0usize;let mut bytes=line.len();
    loop { line.clear();if reader.read_line(&mut line)?==0||line=="\r\n"{break;}
        bytes+=line.len();if bytes>16384{return Err(io::Error::other("headers too large"));}
        if let Some((k,v))=line.split_once(':'){if k.eq_ignore_ascii_case("content-length"){len=v.trim().parse().unwrap_or(usize::MAX);}}
    }
    if len>1_048_576{return reply(&mut s,"413 Payload Too Large",json!({"error":"body limit"}));}
    let mut body=vec![0;len];reader.read_exact(&mut body)?;
    let path=request.split_whitespace().nth(1).unwrap_or("");
    if request.starts_with("GET ")&&path=="/stats"{let st=state.lock().unwrap();return reply(&mut s,"200 OK",json!({"mode":st.mode,"requests":st.requests,"invalid_requests":st.invalid_requests}));}
    let value:Value=match serde_json::from_slice(&body){Ok(v)=>v,Err(_)=>return reply(&mut s,"400 Bad Request",json!({"error":"invalid json"}))};
    if request.starts_with("POST ")&&path=="/control"{
        let mode=value["mode"].as_str().unwrap_or("");
        if !["valid","duplicate","wrong-seat","malformed","rate-limit","timeout"].contains(&mode){return reply(&mut s,"400 Bad Request",json!({"error":"unknown mode"}));}
        state.lock().unwrap().mode=mode.into();return reply(&mut s,"200 OK",json!({"mode":mode}));
    }
    if !request.starts_with("POST ")||path!="/v1/chat/completions"{return reply(&mut s,"404 Not Found",json!({"error":"unknown endpoint"}));}
    let payload:Value=value["messages"][1]["content"].as_str().and_then(|s|serde_json::from_str(s).ok()).unwrap_or(Value::Null);
    let team=payload["controlling_team"].as_u64().unwrap_or(99) as usize;
    let slots=payload["controllable_slots"].as_array().cloned().unwrap_or_default();
    let obs=&payload["observation"];
    let valid=team<2&&!slots.is_empty()&&value["model"]=="duche-test-agent"&&obs["controllable_slots"]==payload["controllable_slots"]&&slots.iter().all(|slot|slot.as_u64().is_some_and(|i|i<10&&i as usize/5==team&&obs["cars"][i as usize]["team"].as_u64()==Some(team as u64)&&obs["cars"][i as usize].get("drift_charge").is_some()));
    let mode={let mut st=state.lock().unwrap();if !valid{st.invalid_requests+=1;}else{st.requests[team]+=1;}st.mode.clone()};
    if !valid{return reply(&mut s,"422 Unprocessable Entity",json!({"error":"invalid team mask or observation"}));}
    if mode=="rate-limit"{return reply(&mut s,"429 Too Many Requests",json!({"error":"injected rate limit"}));}
    if mode=="timeout"{std::thread::sleep(Duration::from_secs(10));}
    let mut agents:Vec<Value>=slots.iter().map(|slot|json!({"slot":slot,"plan":"adaptive","aggression":0.55})).collect();
    if mode=="duplicate"{if agents.len()>1{agents[1]=agents[0].clone();}else{agents.push(agents[0].clone());}}
    if mode=="wrong-seat"{agents[0]["slot"]=json!((1-team)*5);}
    let content=if mode=="malformed"{"{bad-json}".into()}else{json!({"agents":agents}).to_string()};
    reply(&mut s,"200 OK",json!({"choices":[{"message":{"content":content}}]}))
}
fn main()->io::Result<()> {
    let bind=std::env::args().nth(1).unwrap_or_else(||"127.0.0.1:0".into());
    let listener=TcpListener::bind(bind)?;
    if !listener.local_addr()?.ip().is_loopback(){return Err(io::Error::other("mock only permits loopback"));}
    let shared=Arc::new(Mutex::new(State{mode:"valid".into(),..Default::default()}));
    println!("DUCHE_MOCK_LISTEN {}",listener.local_addr()?);io::stdout().flush()?;
    for stream in listener.incoming(){let stream=stream?;let shared=shared.clone();std::thread::spawn(move||{let _=handle(stream,shared);});}
    Ok(())
}
