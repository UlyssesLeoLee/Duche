//! Original synthesized music and cues. Capture remains intentionally silent.
use bevy::{prelude::*,audio::{AudioPlayer,PlaybackSettings,Volume},text::FontSize,ui::Pressed,ui_widgets::Button,picking::{Pickable,hover::Hovered}};
use crate::{Game,comic::{self,Skin}};
#[derive(Component)]pub(crate) struct SoundButton;
#[derive(Component)]pub(crate) struct SoundLabel;
#[derive(Component)]pub(crate) struct GameAudio;
#[derive(Component)]pub(crate) struct Music;
pub(crate) fn setup(mut cmd:Commands){let e=cmd.spawn((Button,Hovered::default(),SoundButton,Skin::Steel,bevy::ui::GlobalZIndex(50),Node{position_type:PositionType::Absolute,left:Val::Px(202.),top:Val::Px(14.),width:Val::Px(105.),height:Val::Px(30.),align_items:AlignItems::Center,justify_content:JustifyContent::Center,border:UiRect::all(Val::Px(1.5)),border_radius:BorderRadius::all(Val::Px(4.)),..default()},BackgroundColor(Color::srgb(0.08,0.15,0.21)),BorderColor::all(Color::srgb(0.70,0.57,0.29)))).id();let t=cmd.spawn((SoundLabel,Text::new("SOUND ON"),comic::font(12.),comic::shadow(),TextColor(Color::WHITE),Pickable::IGNORE)).id();cmd.entity(e).add_child(t);}
pub(crate) fn update(mut cmd:Commands,g:Res<Game>,assets:Res<AssetServer>,keys:Res<ButtonInput<KeyCode>>,buttons:Query<Has<Pressed>,With<SoundButton>>,mut labels:Query<&mut Text,With<SoundLabel>>,mut layout:Query<&mut Node,With<SoundButton>>,all_audio:Query<Entity,With<GameAudio>>,music:Query<Entity,With<Music>>,mut muted:Local<bool>,mut prior:Local<bool>,mut track:Local<Option<u8>>,mut last:Local<(u64,u64,u32,u32,u32,u32)>){
 for mut n in &mut layout{if g.menu{n.left=Val::Auto;n.right=Val::Px(36.);n.top=Val::Px(51.);}else{n.left=Val::Px(202.);n.right=Val::Auto;n.top=Val::Px(14.);}}
 let held=buttons.iter().any(|p|p);if held&&!*prior||keys.just_pressed(KeyCode::KeyM){*muted=!*muted;}*prior=held;
 for mut t in &mut labels{**t=if *muted{"SOUND OFF"}else{"SOUND ON"}.into();}
 if g.capture{return;}if *muted{for e in &all_audio{cmd.entity(e).despawn();}*track=None;return;}
 let s=&g.sim;let next_track=if g.menu||s.ended{0}else if s.boss_spawned&&!s.boss_defeated{2}else{1};
 if *track!=Some(next_track){for e in &music{cmd.entity(e).despawn();}let name=["garage","drive","boss"][next_track as usize];cmd.spawn((GameAudio,Music,AudioPlayer::new(assets.load(format!("audio/music-{name}.wav"))),PlaybackSettings{volume:Volume::Linear(0.18),..PlaybackSettings::LOOP}));*track=Some(next_track);}
 let previous=*last;if previous.0==s.seed&&previous.1==s.tick{return;}let fresh=previous.0==s.seed;
 let cue=if s.ended&&fresh&&previous.1!=s.tick{Some(if s.won{"win"}else{"loss"})}else if fresh&&(s.flow.breakers>previous.2||s.contracts.completed>previous.5||s.level>previous.3){Some("reward")}else if s.hits.iter().any(|h|h.killed){Some("boom")}else if let Some(hit)=s.hits.first(){Some(match hit.kind{4=>"auto",6|7|2=>"energy",8=>"boom",_=>"shot"})}else if s.horn_until==s.tick+24{Some("horn")}else{None};
 if !g.menu{if let Some(cue)=cue{cmd.spawn((GameAudio,AudioPlayer::new(assets.load(format!("audio/{cue}.wav"))),PlaybackSettings{volume:Volume::Linear(0.55),..PlaybackSettings::DESPAWN}));}}
 *last=(s.seed,s.tick,s.flow.breakers,s.level,s.destroyed,s.contracts.completed);
}
