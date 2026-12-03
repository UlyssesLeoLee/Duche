use std::{io::{BufRead,BufReader,Write},net::{TcpListener,TcpStream},time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
use nemesis_core::{World,Input};
fn session(mut socket:TcpStream)->std::io::Result<()> {
 socket.set_nodelay(true)?;socket.set_read_timeout(Some(Duration::from_secs(120)))?;socket.set_write_timeout(Some(Duration::from_secs(5)))?;
 let mut reader=BufReader::new(socket.try_clone()?);let seed=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
 let mut world=World::new(seed);let mut line=String::new();let mut next=Instant::now();
 loop {line.clear();if reader.read_line(&mut line)?==0 {return Ok(());}if line.len()>4096{return Ok(());}
  let Ok(input)=serde_json::from_str::<Input>(&line) else {return Ok(());};
  let now=Instant::now();if now<next {std::thread::sleep(next-now);}next=Instant::now()+Duration::from_micros(33333);
  world.step(input);serde_json::to_writer(&mut socket,&world).map_err(std::io::Error::other)?;socket.write_all(b"\n")?;socket.flush()?;
 }
}
fn main()->std::io::Result<()> {let addr=std::env::args().nth(1).unwrap_or_else(||"127.0.0.1:7410".into());let listener=TcpListener::bind(&addr)?;println!("DUCHE authoritative server {addr}");for socket in listener.incoming(){match socket {Ok(s)=>{std::thread::spawn(move||{if let Err(e)=session(s){eprintln!("session: {e}");}});},Err(e)=>eprintln!("accept: {e}")}}Ok(())}
