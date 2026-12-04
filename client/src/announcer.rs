//! Short, non-blocking combat achievements derived from actual core events.
use bevy::{prelude::*,text::FontSize,picking::Pickable,ui::GlobalZIndex};
use crate::{Game,comic::{self,Skin}};
#[derive(Component)]pub(crate) struct Banner;
#[derive(Component)]pub(crate) struct BannerTitle;
#[derive(Component)]pub(crate) struct BannerDetail;
#[derive(Default)]pub(crate) struct Seen{seed:u64,breakers:u32,combo:u32,bosses:u32,evolved:bool,vehicle_evolved:bool,contracts:u32,ttl:f32}
pub(crate) fn setup(mut cmd:Commands){let root=cmd.spawn((Banner,Skin::Red,Visibility::Hidden,GlobalZIndex(5),Pickable::IGNORE,Node{position_type:PositionType::Absolute,left:Val::Percent(33.),top:Val::Percent(13.),width:Val::Percent(34.),height:Val::Px(60.),align_items:AlignItems::Center,justify_content:JustifyContent::Center,flex_direction:FlexDirection::Column,border:UiRect::all(Val::Px(2.)),border_radius:BorderRadius::all(Val::Px(4.)),..default()},BackgroundColor(Color::srgba(0.03,0.06,0.10,0.93)),BorderColor::all(Color::srgb(0.94,0.68,0.23)))).id();
 for (i,label) in ["",""].into_iter().enumerate(){let mut e=cmd.spawn((Text::new(label),comic::font(if i==0{24.}else{12.}),comic::shadow(),TextColor(Color::srgb(1.,0.79,0.26)),Pickable::IGNORE));if i==0{e.insert(BannerTitle);}else{e.insert(BannerDetail);}let id=e.id();cmd.entity(root).add_child(id);}}
pub(crate) fn update(g:Res<Game>,time:Res<Time>,mut seen:Local<Seen>,mut root:Query<&mut Visibility,With<Banner>>,mut title:Query<&mut Text,(With<BannerTitle>,Without<BannerDetail>)>,mut detail:Query<&mut Text,(With<BannerDetail>,Without<BannerTitle>)>){
 let s=&g.sim;if seen.seed!=s.seed{*seen=Seen{seed:s.seed,..Default::default()};}
 let event=if s.flow.bosses>seen.bosses{Some(("BOSS BROKEN","ROUTE UNLOCKED"))}else if s.flow.breakers>seen.breakers{Some(("GRIDLOCK BREAKER!","+250 SCORE / +2 SCRAP"))}else if s.chassis.evolved&&!seen.vehicle_evolved{Some(("VEHICLE EVOLUTION",s.chassis.name(s.vehicle)))}else if s.evolved&&!seen.evolved{Some(("LEGENDARY EVOLUTION",s.weapon_name()))}else if s.contracts.completed>seen.contracts{Some(("CONTRACT COMPLETE","+350 SCORE / +2 SCRAP"))}else if s.flow.combo>seen.combo&&matches!(s.flow.combo,3|5|10|15|20){Some((match s.flow.combo{3=>"TRIPLE!",5=>"RAMPAGE!",10=>"UNSTOPPABLE!",_=>"LEGENDARY STREAK!"},"VALID TARGETS CLEARED"))}else{None};
 if let Some((t,d))=event{seen.ttl=1.4;for mut x in &mut title{**x=t.into();}for mut x in &mut detail{**x=d.into();}}else if !g.review{seen.ttl=(seen.ttl-time.delta_secs()).max(0.);}
 seen.breakers=s.flow.breakers;seen.combo=s.flow.combo;seen.bosses=s.flow.bosses;seen.evolved=s.evolved;seen.vehicle_evolved=s.chassis.evolved;seen.contracts=s.contracts.completed;
 for mut v in &mut root{*v=if seen.ttl>0.&&!g.menu&&!s.ended&&s.choices.is_empty(){Visibility::Visible}else{Visibility::Hidden};}
}
