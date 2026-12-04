//! Original MOBA-style controls. All weapon effects remain server-authoritative.
use bevy::{prelude::*,ui::Pressed,ui_widgets::Button,picking::hover::Hovered,text::FontSize};
use crate::{Game,comic::{self,Skin}};
use bevy::{window::PrimaryWindow,input::touch::Touches,picking::Pickable};
#[derive(Resource,Default)]pub(crate) struct Drive{pub x:f32,pub y:f32}
#[derive(Component)]pub(crate) struct Thumb;
#[derive(Component)]pub(crate) struct JoystickBase;
#[derive(Component)]pub(crate) struct SkillIcon(Control);
#[derive(Component,Clone,Copy,PartialEq,Eq)]pub(crate) enum Control{Fire,Burst,Rail,Ultimate,Horn,Flash,Upgrade1,Upgrade2,Upgrade3,Restart,Auto,Reroll}
#[derive(Component)]pub(crate) struct ControlLabel(Control);
#[derive(Component)]pub(crate) struct ChoiceArt(usize);
#[derive(Component)]pub(crate) struct ChoiceDetail(usize);
#[derive(Component)]pub(crate) struct ChoiceTier(usize);
fn circle(cmd:&mut Commands,assets:&AssetServer,c:Control,x:f32,y:f32,size:f32,caption:&str,file:&str){
 let node=Node{right:Val::Px(x),position_type:PositionType::Absolute,bottom:Val::Px(y),width:Val::Px(size),height:Val::Px(size),border:UiRect::all(Val::Px(3.)),border_radius:BorderRadius::MAX,justify_content:JustifyContent::Center,align_items:AlignItems::Center,..default()};
 
 let e=cmd.spawn((Button,Hovered::default(),c,bevy::ui::GlobalZIndex(3),node,BorderColor::all(Color::srgb(0.78,0.62,0.32)),BackgroundColor(Color::srgba(0.07,0.12,0.19,0.93)))).id();
 let icon=cmd.spawn((ImageNode::new(assets.load(format!("hud/{file}.png"))),Node{position_type:PositionType::Absolute,width:Val::Percent(100.),height:Val::Percent(100.),..default()},Pickable::IGNORE,SkillIcon(c))).id();cmd.entity(e).add_child(icon);
 let t=cmd.spawn((Text::new(caption),TextFont{font_size:FontSize::Px(if c==Control::Fire{18.}else{14.}),..default()},TextColor(Color::srgb(1.,0.94,0.76)),ControlLabel(c),Node{position_type:PositionType::Absolute,bottom:Val::Px(0.),padding:UiRect::horizontal(Val::Px(4.)),..default()},BackgroundColor(Color::srgba(0.03,0.05,0.08,0.91)),Pickable::IGNORE)).id();cmd.entity(e).add_child(t);
}
pub(crate) fn setup_controls(mut cmd:Commands,assets:Res<AssetServer>){
 // The joystick is one uninterrupted drag surface, independent from combat buttons.
 let base=cmd.spawn((JoystickBase,ImageNode::new(assets.load("hud/joystick.png")),Node{position_type:PositionType::Absolute,left:Val::Px(20.),bottom:Val::Px(22.),width:Val::Px(176.),height:Val::Px(176.),..default()},Pickable::IGNORE,bevy::ui::GlobalZIndex(2))).id();
 let thumb=cmd.spawn((ImageNode::new(assets.load("hud/thumb.png")),Node{position_type:PositionType::Absolute,left:Val::Px(54.),top:Val::Px(54.),width:Val::Px(68.),height:Val::Px(68.),..default()},Pickable::IGNORE,Thumb)).id();cmd.entity(base).add_child(thumb);
 // Wild Rift-inspired attack fan; no overlapping touch targets.
 circle(&mut cmd,&assets,Control::Fire,24.,45.,140.,"ATK","fire");
 circle(&mut cmd,&assets,Control::Burst,191.,93.,86.,"Q","burst");
 circle(&mut cmd,&assets,Control::Rail,133.,186.,86.,"E","rail");
 circle(&mut cmd,&assets,Control::Ultimate,26.,238.,94.,"R","ultimate");
 circle(&mut cmd,&assets,Control::Horn,307.,22.,62.,"H","horn");
 circle(&mut cmd,&assets,Control::Flash,229.,22.,62.,"F","flash");
 let e=cmd.spawn((Button,Hovered::default(),Control::Auto,Skin::Steel,bevy::ui::GlobalZIndex(4),Node{position_type:PositionType::Absolute,right:Val::Px(24.),bottom:Val::Px(8.),width:Val::Px(140.),height:Val::Px(29.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,border:UiRect::all(Val::Px(1.)),border_radius:BorderRadius::all(Val::Px(5.)),..default()},BackgroundColor(Color::srgb(0.08,0.18,0.24)),BorderColor::all(Color::srgb(0.75,0.61,0.35)))).id();let t=cmd.spawn((Text::new("AUTO / ON"),TextFont{font_size:FontSize::Px(12.),..default()},TextColor(Color::WHITE),ControlLabel(Control::Auto),Pickable::IGNORE)).id();cmd.entity(e).add_child(t);
 // Upgrade controls become visible only while the simulation is paused.
 for (i,c) in [Control::Upgrade1,Control::Upgrade2,Control::Upgrade3].into_iter().enumerate(){
 let e=cmd.spawn((Button,Hovered::default(),c,Skin::Steel,Visibility::Hidden,bevy::ui::GlobalZIndex(12),Node{position_type:PositionType::Absolute,left:Val::Percent(33.+i as f32*20.3),top:Val::Percent(28.),width:Val::Percent(19.),height:Val::Percent(43.),border:UiRect::all(Val::Px(2.)),..default()},BackgroundColor(Color::NONE),BorderColor::all(Color::NONE))).id();
 let tier=comic::text(&mut cmd,e,"RARE",15.,Color::srgb(1.,0.77,0.22),comic::at(13.,12.));cmd.entity(tier).insert(ChoiceTier(i));
 let art=cmd.spawn((comic::icon(&assets,0),Node{position_type:PositionType::Absolute,left:Val::Percent(50.),margin:UiRect{left:Val::Px(-60.),..default()},top:Val::Px(41.),width:Val::Px(120.),height:Val::Px(120.),..default()},Pickable::IGNORE,ChoiceArt(i))).id();cmd.entity(e).add_child(art);
 let t=comic::text(&mut cmd,e,"UPGRADE",17.,Color::WHITE,Node{position_type:PositionType::Absolute,left:Val::Px(12.),right:Val::Px(9.),top:Val::Px(173.),..default()});cmd.entity(t).insert(ControlLabel(c));
 let d=comic::text(&mut cmd,e,"",13.,Color::srgb(0.76,0.91,0.97),Node{position_type:PositionType::Absolute,left:Val::Px(12.),right:Val::Px(10.),top:Val::Px(218.),..default()});cmd.entity(d).insert(ChoiceDetail(i));
 comic::text(&mut cmd,e,&format!("[{}]  SELECT",i+1),14.,Color::srgb(1.,0.78,0.29),Node{position_type:PositionType::Absolute,left:Val::Px(14.),bottom:Val::Px(9.),..default()});
 }
 let reroll=cmd.spawn((Button,Hovered::default(),Control::Reroll,Skin::Cyan,Visibility::Hidden,bevy::ui::GlobalZIndex(13),Node{position_type:PositionType::Absolute,left:Val::Percent(42.),top:Val::Percent(74.),width:Val::Percent(16.),height:Val::Px(38.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,border:UiRect::all(Val::Px(2.)),..default()},BackgroundColor(Color::srgb(0.13,0.26,0.33)),BorderColor::all(Color::srgb(0.62,0.76,0.81)))).id();let t=cmd.spawn((Text::new("REROLL"),comic::font(14.),TextColor(Color::WHITE),ControlLabel(Control::Reroll),Pickable::IGNORE)).id();cmd.entity(reroll).add_child(t);
 let e=cmd.spawn((Button,Hovered::default(),Control::Restart,Skin::Gold,Visibility::Hidden,bevy::ui::GlobalZIndex(15),Node{position_type:PositionType::Absolute,left:Val::Percent(41.),top:Val::Percent(65.),width:Val::Percent(18.),height:Val::Px(44.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,border:UiRect::all(Val::Px(3.)),..default()},BackgroundColor(Color::srgb(0.20,0.28,0.36)),BorderColor::all(Color::srgb(0.92,0.68,0.28)))).id();let label=cmd.spawn((Text::new("GARAGE"),comic::font(18.),TextColor(Color::WHITE),ControlLabel(Control::Restart),Pickable::IGNORE)).id();cmd.entity(e).add_child(label);
}
fn upgrade_index(c:Control)->Option<usize>{match c{Control::Upgrade1=>Some(0),Control::Upgrade2=>Some(1),Control::Upgrade3=>Some(2),_=>None}}
fn status(c:Control,g:&Game)->(bool,u64,&'static str){let s=&g.sim;match c{Control::Fire=>(s.has_target(s.primary_range()),s.next_fire.max(if s.weapon==nemesis_core::catalog::Weapon::Autocannon{s.overheated_until}else{0}).saturating_sub(s.tick),"ATK"),Control::Burst=>(s.energy>=15&&s.has_target(s.range*0.8),s.burst_ready.saturating_sub(s.tick),"Q"),Control::Rail=>(s.energy>=25&&s.has_target(s.range*1.6),s.rail_ready.saturating_sub(s.tick),"E"),Control::Horn=>(true,s.horn_ready.saturating_sub(s.tick),"H"),Control::Flash=>(true,s.flash_ready.saturating_sub(s.tick),"F"),Control::Ultimate=>(s.energy>=45&&s.has_target(s.range*1.25),s.ultimate_ready.saturating_sub(s.tick),"R"),Control::Restart=>(true,0,"GARAGE"),_=>(true,0,"UPGRADE")}}
pub(crate) fn update_controls(g:Res<Game>,mut buttons:Query<(&Control,Has<Pressed>,&mut BackgroundColor,&mut BorderColor,&mut Visibility,Option<&mut Skin>),Without<JoystickBase>>,mut joystick:Query<&mut Visibility,(With<JoystickBase>,Without<Control>)>,mut labels:Query<(&ControlLabel,&mut Text),(Without<ChoiceDetail>,Without<ChoiceTier>)>,mut icons:Query<(&SkillIcon,&mut ImageNode),Without<ChoiceArt>>,mut art:Query<(&ChoiceArt,&mut ImageNode),Without<SkillIcon>>,mut details:Query<(&ChoiceDetail,&mut Text),(Without<ControlLabel>,Without<ChoiceTier>)>,mut tiers:Query<(&ChoiceTier,&mut Text),(Without<ControlLabel>,Without<ChoiceDetail>)>,assets:Res<AssetServer>){
 let playing=!g.menu&&!g.paused&&!g.sim.ended&&g.sim.choices.is_empty();for mut v in &mut joystick{*v=if playing{Visibility::Visible}else{Visibility::Hidden};}
 for(c,pressed,mut bg,mut border,mut vis,skin)in &mut buttons{if *c==Control::Reroll{*vis=if !g.menu&&!g.sim.ended&&g.sim.rerolls>0&&!g.sim.choices.is_empty()&&!g.sim.choices.iter().any(|u|matches!(u,nemesis_core::Upgrade::Branch(_))){Visibility::Visible}else{Visibility::Hidden};continue;}if *c==Control::Auto{*vis=if playing{Visibility::Visible}else{Visibility::Hidden};continue;}if *c==Control::Restart{*vis=if g.sim.ended&&!g.menu{Visibility::Visible}else{Visibility::Hidden};continue;}if let Some(i)=upgrade_index(*c){*vis=if g.sim.choices.get(i).is_some()&&!g.sim.ended&&!g.menu{Visibility::Visible}else{Visibility::Hidden};if let Some(u)=g.sim.choices.get(i){let color=if u.is_vehicle()&&u.rarity()<3{Color::srgb(0.20,0.81,0.75)}else{match u.rarity(){4=>Color::srgb(1.,0.35,0.15),3=>Color::srgb(0.94,0.66,0.14),2=>Color::srgb(0.68,0.44,0.92),1=>Color::srgb(0.30,0.70,0.94),_=>Color::srgb(0.56,0.62,0.66)}};border.set_all(color);if let Some(mut skin)=skin{let target=if pressed{Skin::Gold}else{comic::rarity(*u)};if *skin!=target{*skin=target;}}}continue;}
 *vis=if playing{Visibility::Visible}else{Visibility::Hidden};let (target,cd,_)=status(*c,&g);let enabled=target&&cd==0&&!g.sim.ended&&g.sim.choices.is_empty();
 let active=(*c==Control::Horn&&g.sim.tick<g.sim.horn_until)||(*c==Control::Flash&&g.sim.tick<g.sim.flash_until);
 let color=if active{Color::srgb(0.78,0.31,0.12)}else if pressed&&enabled{Color::srgb(0.74,0.40,0.14)}else if !enabled{Color::srgba(0.09,0.12,0.16,0.86)}else if matches!(*c,Control::Fire|Control::Rail|Control::Burst|Control::Ultimate){Color::srgba(0.28,0.13,0.08,0.94)}else{Color::srgba(0.07,0.20,0.28,0.93)};
 bg.0=color;border.set_all(if active||enabled{Color::srgb(0.95,0.72,0.31)}else{Color::srgb(0.32,0.38,0.42)});
 }
 for(icon,mut img)in &mut icons{let(target,cd,_)=status(icon.0,&g);img.color=if cd>0{Color::srgb(0.53,0.55,0.61)}else if !target{Color::srgb(0.66,0.66,0.72)}else{Color::WHITE};}
 for(l,mut t)in &mut labels{if let Some(i)=upgrade_index(l.0){if let Some(u)=g.sim.choices.get(i){**t=comic::title(*u).to_owned();}continue;}if l.0==Control::Reroll{**t=format!("REROLL ({})",g.sim.rerolls);continue;}if l.0==Control::Auto{**t=if g.auto_fire{"AUTO / ON"}else{"AUTO / OFF"}.into();continue;}if l.0==Control::Restart{**t="GARAGE".into();continue;}let(target,cd,name)=status(l.0,&g);**t=if cd>0{format!("{name} {:.1}s",cd as f32/30.)}else if !target&&matches!(l.0,Control::Fire|Control::Rail|Control::Burst|Control::Ultimate){format!("{name}  LOCK")}else{name.to_owned()};}
 for(i,mut image)in &mut art{if let Some(u)=g.sim.choices.get(i.0){let next=comic::icon(&assets,comic::upgrade(*u,g.sim.weapon,g.sim.vehicle));if image.rect!=next.rect{*image=next;}}}
 for(i,mut t)in &mut tiers{if let Some(u)=g.sim.choices.get(i.0){**t=format!("{} / {}",if u.is_vehicle(){"CHASSIS"}else{"WEAPON"},comic::rarity_name(*u));}}
 for(i,mut t)in &mut details{if let Some(u)=g.sim.choices.get(i.0){**t=if let nemesis_core::Upgrade::Vehicle(v)=u{if let Some(k)=v.index(){format!("{}\nRANK {} > {}",u.label().split(" / ").last().unwrap_or(u.label()),g.sim.chassis.ranks[k],g.sim.chassis.ranks[k]+1)}else if *v==nemesis_core::chassis::ChassisUpgrade::Evolution{let mut ch=g.sim.chassis.clone();ch.evolved=true;format!("{}\n{}",ch.name(g.sim.vehicle),ch.passive(g.sim.vehicle))}else{u.label().to_owned()}}else{u.label().to_owned()};}}
}

pub(crate) fn drive(windows:Query<&Window,With<PrimaryWindow>>,mouse:Res<ButtonInput<MouseButton>>,touches:Res<Touches>,scale:Res<bevy::ui::UiScale>,mut mouse_drag:Local<bool>,mut state:ResMut<Drive>,mut thumb:Query<&mut Node,With<Thumb>>){
 let Ok(w)=windows.single() else{return;};let center=Vec2::new(108.*scale.0,w.height()-110.*scale.0);
 let mut point=None;
 if mouse.just_pressed(MouseButton::Left){*mouse_drag=w.cursor_position().is_some_and(|p|p.distance(center)<=88.*scale.0);}
 if !mouse.pressed(MouseButton::Left){*mouse_drag=false;}
 if *mouse_drag{point=w.cursor_position();}
 if let Some(t)=touches.iter().find(|t|t.start_position().distance(center)<=88.*scale.0){point=Some(t.position());}
 let d=point.map(|p|((p-center)/(58.*scale.0)).clamp_length_max(1.)).unwrap_or(Vec2::ZERO);state.x=d.x;state.y=d.y;
 for mut n in &mut thumb{n.left=Val::Px(54.+d.x*48.);n.top=Val::Px(54.+d.y*48.);}
}
