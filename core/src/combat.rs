use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Pending{pub id:u64,pub fired:u64,pub source_x:f32,pub source_pos:f32,pub due:u64,pub damage:u32,pub kind:u8,pub range:f32}
pub const TRIP_LIMIT:u64=30*210;
pub fn distance(x:f32,p:f32,px:f32,pp:f32)->f32{((x-px)*82.).hypot(p-pp)}
