//! Original MOBA-style controls. All weapon effects remain server-authoritative.
use bevy::{prelude::*,ui::Pressed,ui_widgets::Button,picking::hover::Hovered,text::FontSize};
use crate::Game;
#[derive(Component,Clone,Copy,PartialEq,Eq)]pub(crate) enum Control{Left,Right,Forward,Brake,Fire,Burst,Rail,Horn,Flash,Upgrade1,Upgrade2,Upgrade3}
#[derive(Component)]pub(crate) struct ControlLabel(Control);
fn circle(cmd:&mut Commands,c:Control,side:bool,x:f32,y:f32,size:f32,caption:&str){
 let mut node=Node{position_type:PositionType::Absolute,bottom:Val::Px(y),width:Val::Px(size),height:Val::Px(size),border:UiRect::all(Val::Px(3.)),border_radius:BorderRadius::MAX,justify_content:JustifyContent::Center,align_items:AlignItems::Center,..default()};
 if side{node.left=Val::Px(x);}else{node.right=Val::Px(x);}
 let e=cmd.spawn((Button,Hovered::default(),c,bevy::ui::GlobalZIndex(3),node,BorderColor::all(Color::srgb(0.78,0.62,0.32)),BackgroundColor(Color::srgba(0.07,0.12,0.19,0.93)))).id();
 let t=cmd.spawn((Text::new(caption),TextFont{font_size:FontSize::Px(if c==Control::Fire{23.}else{16.}),..default()},TextColor(Color::srgb(0.98,0.91,0.72)),ControlLabel(c))).id();cmd.entity(e).add_child(t);
}
pub(crate) fn setup_controls(mut cmd:Commands){
 // Four directional controls surround an independent movement hub.
 cmd.spawn((Node{position_type:PositionType::Absolute,left:Val::Px(18.),bottom:Val::Px(16.),width:Val::Px(208.),height:Val::Px(208.),border:UiRect::all(Val::Px(2.)),border_radius:BorderRadius::MAX,..default()},BorderColor::all(Color::srgba(0.42,0.62,0.73,0.7)),BackgroundColor(Color::srgba(0.04,0.08,0.14,0.70))));
 circle(&mut cmd,Control::Left,true,29.,90.,64.,"<");
 circle(&mut cmd,Control::Right,true,150.,90.,64.,">");
 circle(&mut cmd,Control::Forward,true,89.,151.,64.,"GO");
 circle(&mut cmd,Control::Brake,true,89.,28.,64.,"STOP");
 cmd.spawn((Text::new("DRIVE"),TextFont{font_size:FontSize::Px(15.),..default()},TextColor(Color::srgb(0.55,0.75,0.85)),Node{position_type:PositionType::Absolute,left:Val::Px(96.),bottom:Val::Px(110.),..default()}));
 circle(&mut cmd,Control::Fire,false,24.,25.,120.,"FIRE");
 circle(&mut cmd,Control::Burst,false,145.,65.,82.,"BURST");
 circle(&mut cmd,Control::Rail,false,90.,151.,82.,"RAIL");
 circle(&mut cmd,Control::Horn,false,235.,22.,70.,"HORN");
 circle(&mut cmd,Control::Flash,false,310.,22.,70.,"FLASH");
 // Upgrade controls become visible only while the simulation is paused.
 for (i,c) in [Control::Upgrade1,Control::Upgrade2,Control::Upgrade3].into_iter().enumerate(){let e=cmd.spawn((Button,Hovered::default(),c,Visibility::Hidden,bevy::ui::GlobalZIndex(12),Node{position_type:PositionType::Absolute,left:Val::Percent(35.),top:Val::Percent(32.+i as f32*12.),width:Val::Percent(30.),height:Val::Px(65.),border:UiRect::all(Val::Px(2.)),border_radius:BorderRadius::all(Val::Px(12.)),justify_content:JustifyContent::Center,align_items:AlignItems::Center,..default()},BackgroundColor(Color::srgb(0.11,0.19,0.25)),BorderColor::all(Color::srgb(0.9,0.72,0.32)))).id();
 let t=cmd.spawn((Text::new("UPGRADE"),TextFont{font_size:FontSize::Px(18.),..default()},TextColor(Color::WHITE),ControlLabel(c))).id();cmd.entity(e).add_child(t);}
}
fn upgrade_index(c:Control)->Option<usize>{match c{Control::Upgrade1=>Some(0),Control::Upgrade2=>Some(1),Control::Upgrade3=>Some(2),_=>None}}
fn status(c:Control,g:&Game)->(bool,u64,&'static str){let s=&g.sim;match c{Control::Fire=>(s.has_target(s.range),s.next_fire.saturating_sub(s.tick),"FIRE"),Control::Burst=>(s.has_target(s.range*0.8),s.burst_ready.saturating_sub(s.tick),"BURST"),Control::Rail=>(s.has_target(s.range*1.6),s.rail_ready.saturating_sub(s.tick),"RAIL"),Control::Horn=>(true,s.horn_ready.saturating_sub(s.tick),"HORN"),Control::Flash=>(true,s.flash_ready.saturating_sub(s.tick),"FLASH"),Control::Left=>(s.player_lane>0,0,"<"),Control::Right=>(s.player_lane<2,0,">"),Control::Forward=>(true,0,"GO"),Control::Brake=>(true,0,"STOP"),_=>(true,0,"UPGRADE")}}
pub(crate) fn update_controls(g:Res<Game>,mut buttons:Query<(&Control,Has<Pressed>,&mut BackgroundColor,&mut BorderColor,&mut Visibility)>,mut labels:Query<(&ControlLabel,&mut Text)>){
 for(c,pressed,mut bg,mut border,mut vis)in &mut buttons{if let Some(i)=upgrade_index(*c){*vis=if g.sim.choices.get(i).is_some(){Visibility::Visible}else{Visibility::Hidden};continue;}
 let (target,cd,_)=status(*c,&g);let enabled=target&&cd==0&&!g.sim.ended&&g.sim.choices.is_empty();
 let active=(*c==Control::Horn&&g.sim.tick<g.sim.horn_until)||(*c==Control::Flash&&g.sim.tick<g.sim.flash_until);
 let color=if active{Color::srgb(0.78,0.31,0.12)}else if pressed&&enabled{Color::srgb(0.74,0.40,0.14)}else if !enabled{Color::srgba(0.09,0.12,0.16,0.86)}else if matches!(*c,Control::Fire|Control::Rail|Control::Burst){Color::srgba(0.28,0.13,0.08,0.94)}else{Color::srgba(0.07,0.20,0.28,0.93)};
 bg.0=color;border.set_all(if active||enabled{Color::srgb(0.95,0.72,0.31)}else{Color::srgb(0.32,0.38,0.42)});
 }
 for(l,mut t)in &mut labels{if let Some(i)=upgrade_index(l.0){if let Some(u)=g.sim.choices.get(i){**t=u.label().to_owned();}continue;}let(target,cd,name)=status(l.0,&g);**t=if cd>0{format!("{name}\n{:.1}s",cd as f32/30.)}else if !target&&matches!(l.0,Control::Fire|Control::Rail|Control::Burst){format!("{name}\nLOCK")}else{name.to_owned()};}
}
