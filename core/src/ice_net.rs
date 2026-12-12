//! Versioned Ice Breakout wire protocol. Only input commands travel from client to authority.
use serde::{Serialize,Deserialize};
use crate::ice::{Input,Role,World};
pub const VERSION:u16=4;
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]pub struct Rating{pub points:i32,pub wins:u32,pub losses:u32,pub draws:u32}
impl Default for Rating{fn default()->Self{Self{points:1000,wins:0,losses:0,draws:0}}}
pub const MAX_REQUEST:usize=4096;
pub const MAX_REPLY:usize=262144;
pub const MAX_UDP_REQUEST:usize=1200;
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct UdpInput{pub version:u16,pub room:u64,pub slot:usize,pub token:String,pub seq:u64,pub input:Input}
#[derive(Debug,Serialize,Deserialize)]pub enum Request{
 Join{version:u16,role:Role,room:Option<u64>,resume:Option<String>,#[serde(default)]account:Option<String>,#[serde(default)]ranked:bool,#[serde(default)]ticket:Option<String>},
 Input{seq:u64,input:Input},Snapshot,Ping
}
#[derive(Debug,Serialize,Deserialize)]pub enum Reply{
 Joined{room:u64,slot:usize,token:String,account:Option<String>,rating:Rating,ranked:bool},
 Snapshot{room:u64,ack:u64,humans:usize,started:bool,world:World,rating:Rating},
 Error{message:String},Pong
}
/// Reject oversized frames before allocating unbounded memory.
pub fn read_frame<R:std::io::BufRead>(reader:&mut R,max:usize)->std::io::Result<Option<Vec<u8>>>{
 let mut data=Vec::new();loop{let buf=reader.fill_buf()?;if buf.is_empty(){return if data.is_empty(){Ok(None)}else{Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof,"partial frame"))};}let end=buf.iter().position(|b|*b==b'\n');let n=end.map(|i|i+1).unwrap_or(buf.len());if data.len()+n>max{return Err(std::io::Error::new(std::io::ErrorKind::InvalidData,"oversize frame"));}data.extend_from_slice(&buf[..n]);reader.consume(n);if end.is_some(){return Ok(Some(data));}}
}
pub fn write_frame<W:std::io::Write,T:Serialize>(w:&mut W,value:&T)->std::io::Result<()>{serde_json::to_writer(&mut *w,value).map_err(std::io::Error::other)?;w.write_all(b"\n")?;w.flush()}
