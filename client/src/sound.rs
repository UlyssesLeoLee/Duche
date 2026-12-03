//! Original generated audio cues; headless capture intentionally silent.
use bevy::{prelude::*,audio::{AudioPlayer,PlaybackSettings}};
use crate::Game;
pub(crate) fn update(mut cmd:Commands,g:Res<Game>,assets:Res<AssetServer>,mut last:Local<(u64,u64,u32,u32,u32)>){
 if g.capture{return;}let s=&g.sim;let previous=*last;if previous.0==s.seed&&previous.1==s.tick{return;}let fresh=previous.0==s.seed;
 let cue=if s.ended&&fresh&&previous.1!=s.tick{Some(if s.won{"win"}else{"loss"})}else if fresh&&s.flow.breakers>previous.2{Some("reward")}else if fresh&&s.level>previous.3{Some("reward")}else if s.hits.iter().any(|h|h.killed){Some("boom")}else if let Some(hit)=s.hits.first(){Some(match hit.kind{4=>"auto",6|7|2=>"energy",8=>"boom",_=>"shot"})}else if s.horn_until==s.tick+24{Some("horn")}else{None};
 if let Some(cue)=cue{cmd.spawn((AudioPlayer::new(assets.load(format!("audio/{cue}.wav"))),PlaybackSettings::DESPAWN));}*last=(s.seed,s.tick,s.flow.breakers,s.level,s.destroyed);
}
