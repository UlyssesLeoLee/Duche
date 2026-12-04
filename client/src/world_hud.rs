//! Screen-space indicators for real 3D traffic entities; no fabricated stats.
use bevy::{prelude::*,text::FontSize,picking::Pickable,ui::GlobalZIndex};
use crate::{Game,Follow,location};
#[derive(Component)]pub(crate) struct Indicator(usize);
#[derive(Component)]pub(crate) struct Fill(usize);
#[derive(Component)]pub(crate) struct Caption(usize);
#[derive(Component)]pub(crate) struct Impact{ttl:f32}
pub(super) fn setup(mut cmd:Commands){
 for i in 0..65{
 let e=cmd.spawn((Node{position_type:PositionType::Absolute,width:Val::Px(68.),height:Val::Px(9.),border:UiRect::all(Val::Px(2.)),..default()},BackgroundColor(Color::srgb(0.09,0.10,0.15)),BorderColor::all(Color::srgb(0.015,0.02,0.03)),Visibility::Hidden,Indicator(i),Pickable::IGNORE,GlobalZIndex(1))).id();
 let fill=cmd.spawn((Node{position_type:PositionType::Absolute,width:Val::Px(64.),height:Val::Px(5.),..default()},BackgroundColor(Color::srgb(0.34,0.9,0.24)),Fill(i),Pickable::IGNORE)).id();cmd.entity(e).add_child(fill);
 let caption=cmd.spawn((Text::new(""),TextFont{font_size:FontSize::Px(11.),..default()},TextColor(Color::srgb(1.,0.90,0.65)),Node{position_type:PositionType::Absolute,top:Val::Px(-17.),..default()},Caption(i),Pickable::IGNORE)).id();cmd.entity(e).add_child(caption);
 }
}
pub(super) fn update(mut cmd:Commands,g:Res<Game>,cam:Query<(&Camera,&GlobalTransform),With<Follow>>,time:Res<Time>,scale:Res<bevy::ui::UiScale>,mut indicators:Query<(&Indicator,&mut Node,&mut Visibility),(Without<Fill>,Without<Impact>)>,mut fills:Query<(&Fill,&mut Node,&mut BackgroundColor),(Without<Indicator>,Without<Impact>)>,mut captions:Query<(&Caption,&mut Text)>,mut impacts:Query<(Entity,&mut Impact,&mut Node),(Without<Indicator>,Without<Fill>)>,mut last:Local<u64>){
 let Ok((camera,transform))=cam.single()else{return;};let s=&g.sim;
 let data=|i:usize|->Option<(Vec3,f32,Color,&'static str)>{if i==0{return Some((location(s.player_x,s.pos,s.pos)+Vec3::Y*2.65,s.integrity as f32/100.,Color::srgb(0.36,0.88,0.22),if s.tick<s.horn_until{"EXPOSED"}else{"YOU"}));}let c=s.cars.get(i-1)?;if !c.vulnerable(s.tick)&&c.rank!=nemesis_core::Rank::Boss{return None;}Some((location(c.x,c.pos,s.pos)+Vec3::Y*2.1,c.hp as f32/c.max_hp.max(1)as f32,Color::srgb(1.,0.22,0.09),if c.rank==nemesis_core::Rank::Boss{if s.boss_shielded(c)&&c.vulnerable(s.tick){"BOSS / SHIELD"}else if c.vulnerable(s.tick){"BOSS / OPEN"}else if c.horn_next.saturating_sub(s.tick)<=15{"BOSS / READY"}else{"BOSS / WAIT"}}else if c.rank==nemesis_core::Rank::Elite{"ELITE"}else if s.tick<c.horn_until{"HORN"}else{c.behavior.map(|b|b.label()).unwrap_or("TARGET")}))};
 for(i,mut n,mut v)in &mut indicators{if let Some((p,_,_,_))=data(i.0){if let Ok(screen)=camera.world_to_viewport(transform,p){n.left=Val::Px(screen.x/scale.0-34.);n.top=Val::Px(screen.y/scale.0-12.);*v=Visibility::Visible;continue;}}*v=Visibility::Hidden;}
 for(i,mut n,mut bg)in &mut fills{if let Some((_,hp,c,_))=data(i.0){n.width=Val::Px(64.*hp.clamp(0.,1.));bg.0=c;}}
 for(i,mut t)in &mut captions{if let Some((_,_,_,label))=data(i.0){**t=label.to_owned();}}
 if *last!=s.tick{*last=s.tick;for h in &s.hits{let p=location(h.x,h.pos,s.pos)+Vec3::Y*2.0;if let Ok(screen)=camera.world_to_viewport(transform,p){cmd.spawn((Text::new(if h.killed{format!("{} {}",if h.kind==3{"KRAK!"}else{"BOOM!"},h.damage)}else if h.critical{format!("CRIT {}",h.damage)}else{format!("{}",h.damage)}),TextFont{font_size:FontSize::Px(if h.killed{32.}else if h.critical{25.}else{16.}),..default()},TextColor(Color::srgb(1.,0.77,0.14)),BackgroundColor(Color::srgba(0.05,0.025,0.02,0.9)),Node{position_type:PositionType::Absolute,left:Val::Px(screen.x/scale.0-48.),top:Val::Px(screen.y/scale.0-30.),padding:UiRect::all(Val::Px(4.)),border_radius:BorderRadius::all(Val::Px(4.)),..default()},Impact{ttl:0.75},GlobalZIndex(2),Pickable::IGNORE));}}}
 if g.review{return;}for(e,mut i,mut n)in &mut impacts{i.ttl-=time.delta_secs();if i.ttl<=0.{cmd.entity(e).despawn();}else if let Val::Px(y)=n.top{n.top=Val::Px(y-22.*time.delta_secs());}}
}
