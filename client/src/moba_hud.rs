//! Original MOBA HUD: live telemetry only; future team modes can supply the same view.
use bevy::{prelude::*,text::FontSize};
use crate::Game;
#[derive(Component)]enum Label{Score,Status,Event,Build,Route,MapTitle}
#[derive(Component)]struct Armor;
#[derive(Component)]struct Progress;
#[derive(Component)]struct MapDot(usize);
fn ink()->Color{Color::srgba(0.035,0.065,0.105,0.92)}
fn gold()->Color{Color::srgb(0.91,0.72,0.38)}
fn cyan()->Color{Color::srgb(0.42,0.81,0.91)}
fn panel(cmd:&mut Commands,node:Node)->Entity{cmd.spawn((node,BackgroundColor(ink()),BorderColor::all(Color::srgba(0.55,0.68,0.78,0.55)))).id()}
fn text(cmd:&mut Commands,parent:Entity,s:&str,size:f32,c:Color,node:Node,label:Option<Label>){let e=cmd.spawn((Text::new(s),TextFont{font_size:FontSize::Px(size),..default()},TextColor(c),node)).id();if let Some(l)=label{cmd.entity(e).insert(l);}cmd.entity(parent).add_child(e);}
fn at(x:f32,y:f32)->Node{Node{position_type:PositionType::Absolute,left:Val::Px(x),top:Val::Px(y),..default()}}
fn rect(x:f32,y:f32,w:f32,h:f32)->Node{Node{position_type:PositionType::Absolute,left:Val::Px(x),top:Val::Px(y),width:Val::Px(w),height:Val::Px(h),..default()}}
fn shell()->Node{Node{position_type:PositionType::Absolute,border:UiRect::all(Val::Px(1.)),border_radius:BorderRadius::all(Val::Px(9.)),..default()}}
pub(crate) fn setup(mut cmd:Commands){
 // Upper-left minimap: real lane positions, not a decorative map.
 let map=panel(&mut cmd,Node{left:Val::Px(20.),top:Val::Px(20.),width:Val::Px(180.),height:Val::Px(200.),..shell()});
 text(&mut cmd,map,"TRAFFIC / LIVE",15.,gold(),at(12.,8.),None);
 for lane in 0..3{let e=cmd.spawn((rect(25.+lane as f32*45.,36.,36.,145.),BackgroundColor(Color::srgb(0.13,0.19,0.25)))).id();cmd.entity(map).add_child(e);}
 for i in 0..64{let e=cmd.spawn((rect(0.,0.,9.,12.),BackgroundColor(cyan()),Visibility::Hidden,MapDot(i))).id();cmd.entity(map).add_child(e);}
 text(&mut cmd,map,"SECTOR 01",12.,Color::WHITE,at(12.,181.),Some(Label::MapTitle));
 // Match header: keep slots for objectives and time, no fake team score.
 let score=panel(&mut cmd,Node{left:Val::Percent(34.),top:Val::Px(16.),width:Val::Percent(32.),height:Val::Px(65.),..shell()});
 text(&mut cmd,score,"DUCHE   /   SOLO RUN",16.,gold(),at(14.,6.),None);
 text(&mut cmd,score,"",19.,Color::WHITE,at(14.,28.),Some(Label::Score));
 let bar=cmd.spawn((rect(14.,54.,0.,4.),BackgroundColor(cyan()),Progress)).id();cmd.entity(score).add_child(bar);
 let event=panel(&mut cmd,Node{right:Val::Px(20.),top:Val::Px(20.),width:Val::Px(250.),height:Val::Px(80.),..shell()});
 text(&mut cmd,event,"TRAFFIC FEED",13.,gold(),at(12.,8.),None);
 text(&mut cmd,event,"",15.,Color::WHITE,at(12.,32.),Some(Label::Event));
 // Bottom-center player frame and item strip.
 let player=panel(&mut cmd,Node{left:Val::Percent(25.),bottom:Val::Px(16.),width:Val::Percent(34.),height:Val::Px(105.),..shell()});
 text(&mut cmd,player,"ARMORED DRIVER",14.,gold(),at(12.,7.),None);
 text(&mut cmd,player,"",15.,Color::WHITE,at(12.,25.),Some(Label::Status));
 let track=cmd.spawn((rect(12.,48.,240.,8.),BackgroundColor(Color::srgb(0.17,0.23,0.29)))).id();cmd.entity(player).add_child(track);
 let hp=cmd.spawn((rect(12.,48.,240.,8.),BackgroundColor(cyan()),Armor)).id();cmd.entity(player).add_child(hp);
 text(&mut cmd,player,"",13.,cyan(),at(12.,63.),Some(Label::Build));
 text(&mut cmd,player,"",12.,gold(),at(12.,82.),Some(Label::Route));
}
pub(crate) fn update(g:Res<Game>,mut labels:Query<(&Label,&mut Text)>,mut armor:Query<&mut Node,(With<Armor>,Without<Progress>,Without<MapDot>)>,mut progress:Query<&mut Node,(With<Progress>,Without<Armor>,Without<MapDot>)>,mut dots:Query<(&MapDot,&mut Node,&mut BackgroundColor,&mut Visibility),(Without<Armor>,Without<Progress>)>){
 let s=&g.sim;let seconds=s.tick/30;let active=s.tick<s.horn_until||s.tick<s.flash_until;
 for(l,mut t)in &mut labels{**t=match l{Label::Score=>format!("SECTOR {} / 5     {:02}:{:02}     KO {}",s.stage,seconds/60,seconds%60,s.destroyed),Label::Status=>format!("LV {}     ARMOR {} / 100     {}",s.level+1,s.integrity,if active{"EXPOSED"}else{"SAFE"}),Label::Event=>s.message.clone(),Label::Build=>format!("DMG {}   RATE {:.1}/s   RANGE {:.0}",s.damage,30./s.rate as f32,s.range),Label::Route=>format!("SCRAP {} / {}   SPEED {:.0}   TARGETS {}",s.scrap,s.cost(),s.speed,s.cars.iter().filter(|c|c.vulnerable(s.tick)).count()),Label::MapTitle=>format!("SECTOR {:02} / 05",s.stage)};}
 for mut n in &mut armor{n.width=Val::Px(240.*s.integrity as f32/100.);}
 for mut n in &mut progress{n.width=Val::Px(220.*(s.pos/3250.).clamp(0.,1.));}
 for(d,mut n,mut bg,mut v)in &mut dots{let data=if d.0==0{Some((s.player_x,0.,cyan()))}else{s.cars.get(d.0-1).map(|c|(c.x,c.pos-s.pos,if c.vulnerable(s.tick){Color::srgb(1.,0.32,0.18)}else{Color::srgb(0.64,0.69,0.75)}))};if let Some((x,z,c))=data.filter(|(_,z,_)|*z>= -70.&&*z<=650.){n.left=Val::Px(38.+x*45.);n.top=Val::Px(165.-(z/650.*120.));bg.0=c;*v=Visibility::Visible;}else{*v=Visibility::Hidden;}}
}
