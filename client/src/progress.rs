//! Local profile, independent of simulation and capture runs. No power advantage.
use bevy::{prelude::*,text::FontSize,picking::Pickable};
use serde_json::{Value,json};
use crate::Game;
#[derive(Resource)]pub(crate) struct Profile{path:Option<std::path::PathBuf>,data:Value,last:Option<(u64,u64)>}
impl Profile{
 pub fn load(capture:bool)->Self{let path=if capture{None}else{std::env::var_os("LOCALAPPDATA").or_else(||std::env::var_os("XDG_DATA_HOME")).or_else(||std::env::var_os("HOME").map(|h|std::path::PathBuf::from(h).join(".local/share").into_os_string())).map(|p|std::path::PathBuf::from(p).join("duche/profile.json"))};let data=path.as_ref().and_then(|p|std::fs::read(p).ok()).and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or(json!({}));Self{path,data,last:None}}
 fn n(&self,k:&str)->u64{self.data.get(k).and_then(Value::as_u64).unwrap_or(0)}
 fn save(&self){if let Some(p)=&self.path{let result=(||->std::io::Result<()>{if let Some(parent)=p.parent(){std::fs::create_dir_all(parent)?;}let temp=p.with_extension("tmp");std::fs::write(&temp,self.data.to_string())?;std::fs::rename(temp,p)?;Ok(())})();if let Err(e)=result{warn!("Profile save failed: {e}");}}}
}
#[derive(Component)]pub(crate) struct ProfileText;
pub(crate) fn setup(mut cmd:Commands){cmd.spawn((ProfileText,Text::new(""),TextFont{font_size:FontSize::Px(14.),..default()},TextColor(Color::srgb(1.,0.79,0.43)),Node{position_type:PositionType::Absolute,left:Val::Percent(18.),top:Val::Percent(76.),..default()},bevy::ui::GlobalZIndex(32),Pickable::IGNORE,Visibility::Hidden));}
pub(crate) fn update(g:Res<Game>,mut p:ResMut<Profile>,mut label:Query<(&mut Text,&mut Visibility),With<ProfileText>>){let s=&g.sim;if s.ended&&p.last!=Some((s.seed,s.tick)){p.last=Some((s.seed,s.tick));let data=json!({"runs":p.n("runs")+1,"wins":p.n("wins")+s.won as u64,"best_score":p.n("best_score").max(s.flow.score),"best_combo":p.n("best_combo").max(s.flow.best_combo as u64),"total_flow":p.n("total_flow")+s.flow.released as u64,"evolutions":p.n("evolutions")+s.flow.evolutions as u64});p.data=data;p.save();}
 for(mut t,mut v)in &mut label{*v=if g.menu{Visibility::Visible}else{Visibility::Hidden};**t=format!("G: {}  |  RUNS {}  WINS {}  BEST {}  FLOW {}",g.difficulty.name(),p.n("runs"),p.n("wins"),p.n("best_score"),p.n("total_flow"));}}
