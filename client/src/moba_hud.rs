//! Original MOBA HUD: live telemetry only; future team modes can supply the same view.
use bevy::{prelude::*,text::FontSize};
use crate::Game;
#[derive(Component)]pub(crate) enum Label{Score,Status,Event,Build,Route,MapTitle,Gear(usize),Result,UpgradeTitle,Pressure,Traffic,Summary,Combo,Contract,RunMode,Chassis}
#[derive(Component)]pub(crate) struct Armor;
#[derive(Component)]pub(crate) struct Progress;
#[derive(Component)]pub(crate) struct MapDot(usize);
#[derive(Component)]pub(crate) struct DelayMeter;
#[derive(Component)]pub(crate) struct UpgradePanel;
#[derive(Component)]pub(crate) struct ResultPanel;
fn ink()->Color{Color::srgba(0.035,0.065,0.105,0.92)}
fn gold()->Color{Color::srgb(0.91,0.72,0.38)}
fn cyan()->Color{Color::srgb(0.42,0.81,0.91)}
fn panel(cmd:&mut Commands,node:Node)->Entity{cmd.spawn((node,BackgroundColor(ink()),BorderColor::all(gold()))).id()}
fn text(cmd:&mut Commands,parent:Entity,s:&str,size:f32,c:Color,node:Node,label:Option<Label>){let e=cmd.spawn((Text::new(s),TextFont{font_size:FontSize::Px(size),..default()},TextColor(c),node)).id();if let Some(l)=label{cmd.entity(e).insert(l);}cmd.entity(parent).add_child(e);}
fn at(x:f32,y:f32)->Node{Node{position_type:PositionType::Absolute,left:Val::Px(x),top:Val::Px(y),..default()}}
fn rect(x:f32,y:f32,w:f32,h:f32)->Node{Node{position_type:PositionType::Absolute,left:Val::Px(x),top:Val::Px(y),width:Val::Px(w),height:Val::Px(h),..default()}}
fn shell()->Node{Node{position_type:PositionType::Absolute,border:UiRect::all(Val::Px(3.)),border_radius:BorderRadius::all(Val::Px(5.)),..default()}}
pub(crate) fn setup(mut cmd:Commands,assets:Res<AssetServer>){
 // Upper-left minimap: real lane positions, not a decorative map.
 let map=panel(&mut cmd,Node{left:Val::Px(20.),top:Val::Px(20.),width:Val::Px(160.),height:Val::Px(174.),..shell()});
 text(&mut cmd,map,"TRAFFIC / LIVE",13.,gold(),at(10.,7.),None);
 for lane in 0..3{let e=cmd.spawn((rect(21.+lane as f32*39.,29.,31.,124.),BackgroundColor(Color::srgb(0.13,0.19,0.25)))).id();cmd.entity(map).add_child(e);}
 for i in 0..64{let e=cmd.spawn((rect(0.,0.,9.,12.),BackgroundColor(cyan()),Visibility::Hidden,MapDot(i))).id();cmd.entity(map).add_child(e);}
 text(&mut cmd,map,"SECTOR 01",12.,Color::WHITE,at(10.,153.),Some(Label::MapTitle));
 let traffic=panel(&mut cmd,Node{left:Val::Px(20.),top:Val::Px(204.),width:Val::Px(160.),height:Val::Px(81.),..shell()});text(&mut cmd,traffic,"LANE LOAD",12.,gold(),at(10.,5.),None);text(&mut cmd,traffic,"",12.,Color::WHITE,at(10.,24.),Some(Label::Traffic));
 // Match header: keep slots for objectives and time, no fake team score.
 let score=panel(&mut cmd,Node{left:Val::Percent(36.),top:Val::Px(8.),width:Val::Percent(28.),height:Val::Px(56.),..shell()});
 text(&mut cmd,score,"DUCHE   /   SOLO RUN",16.,gold(),at(14.,6.),Some(Label::RunMode));
 text(&mut cmd,score,"",19.,Color::WHITE,at(14.,25.),Some(Label::Score));
 let bar=cmd.spawn((rect(14.,45.,0.,4.),BackgroundColor(cyan()),Progress)).id();cmd.entity(score).add_child(bar);
 let event=panel(&mut cmd,Node{right:Val::Px(16.),top:Val::Px(90.),width:Val::Px(224.),height:Val::Px(56.),..shell()});
 text(&mut cmd,event,"TRAFFIC FEED",13.,gold(),at(12.,8.),None);
 text(&mut cmd,event,"",11.,Color::WHITE,at(12.,28.),Some(Label::Event));
 let combo=panel(&mut cmd,Node{right:Val::Px(16.),top:Val::Px(154.),width:Val::Px(224.),height:Val::Px(58.),..shell()});text(&mut cmd,combo,"",17.,gold(),at(10.,5.),Some(Label::Combo));
 let contract=panel(&mut cmd,Node{right:Val::Px(16.),top:Val::Px(220.),width:Val::Px(224.),height:Val::Px(52.),..shell()});text(&mut cmd,contract,"OPTIONAL CONTRACT",11.,cyan(),at(10.,5.),None);text(&mut cmd,contract,"",12.,Color::WHITE,at(10.,24.),Some(Label::Contract));
 // Bottom-center player frame and item strip.
 let player=panel(&mut cmd,Node{left:Val::Percent(21.),bottom:Val::Px(17.),width:Val::Px(422.),height:Val::Px(126.),..shell()});
 let avatar=cmd.spawn((ImageNode::new(assets.load("hud/portrait.png")),rect(5.,5.,80.,80.),bevy::picking::Pickable::IGNORE)).id();cmd.entity(player).add_child(avatar);
 text(&mut cmd,player,"",14.,Color::WHITE,at(94.,4.),Some(Label::Status));
 let track=cmd.spawn((rect(94.,24.,312.,12.),BackgroundColor(Color::srgb(0.13,0.21,0.20)))).id();cmd.entity(player).add_child(track);
 let hp=cmd.spawn((rect(94.,24.,312.,12.),BackgroundColor(Color::srgb(0.30,0.81,0.30)),Armor)).id();cmd.entity(player).add_child(hp);
 text(&mut cmd,player,"",11.,cyan(),at(94.,39.),Some(Label::Route));
 text(&mut cmd,player,"",11.,gold(),at(94.,54.),Some(Label::Build));
 text(&mut cmd,player,"",11.,cyan(),at(94.,71.),Some(Label::Chassis));
 for i in 0..6{let e=cmd.spawn((Node{border:UiRect::all(Val::Px(1.5)),border_radius:BorderRadius::all(Val::Px(3.)),..rect(94.+i as f32*52.,91.,48.,26.)},BackgroundColor(Color::srgb(0.09,0.16,0.22)),BorderColor::all(gold()))).id();cmd.entity(player).add_child(e);text(&mut cmd,e,"",10.,Color::WHITE,at(3.,5.),Some(Label::Gear(i)));}
 // Top right mission pressure meter.
 let objective=panel(&mut cmd,Node{right:Val::Px(16.),top:Val::Px(12.),width:Val::Px(224.),height:Val::Px(70.),..shell()});
 text(&mut cmd,objective,"OBJECTIVE / REACH EXIT",13.,gold(),at(12.,8.),None);
 text(&mut cmd,objective,"",13.,Color::WHITE,at(12.,29.),Some(Label::Pressure));
 let track=cmd.spawn((rect(12.,51.,198.,7.),BackgroundColor(Color::srgb(0.15,0.21,0.27)))).id();cmd.entity(objective).add_child(track);
 let meter=cmd.spawn((rect(12.,51.,0.,7.),BackgroundColor(Color::srgb(0.93,0.29,0.15)),DelayMeter)).id();cmd.entity(objective).add_child(meter);
 // Modal sits behind the existing clickable upgrade cards.
 let upgrade=panel(&mut cmd,Node{left:Val::Percent(30.),top:Val::Percent(19.),width:Val::Percent(40.),height:Val::Percent(51.),..shell()});
 cmd.entity(upgrade).insert((UpgradePanel,Visibility::Hidden,bevy::ui::GlobalZIndex(10)));
 text(&mut cmd,upgrade,"",22.,gold(),at(22.,12.),Some(Label::UpgradeTitle));
 text(&mut cmd,upgrade,"SALVAGE RECOVERED / RUN PAUSED",14.,cyan(),at(22.,44.),None);
 let result=panel(&mut cmd,Node{left:Val::Percent(30.),top:Val::Percent(30.),width:Val::Percent(40.),height:Val::Percent(32.),..shell()});
 cmd.entity(result).insert((ResultPanel,Visibility::Hidden,bevy::ui::GlobalZIndex(14)));
 text(&mut cmd,result,"",25.,gold(),at(22.,20.),Some(Label::Result));
 text(&mut cmd,result,"",16.,cyan(),at(22.,60.),Some(Label::Summary));
}
pub(crate) fn update(g:Res<Game>,mut labels:Query<(&Label,&mut Text)>,mut armor:Query<&mut Node,(With<Armor>,Without<Progress>,Without<MapDot>,Without<DelayMeter>)>,mut progress:Query<&mut Node,(With<Progress>,Without<Armor>,Without<MapDot>,Without<DelayMeter>)>,mut dots:Query<(&MapDot,&mut Node,&mut BackgroundColor,&mut Visibility),(Without<Armor>,Without<Progress>,Without<DelayMeter>,Without<UpgradePanel>,Without<ResultPanel>)>,mut delay:Query<&mut Node,(With<DelayMeter>,Without<Armor>,Without<Progress>,Without<MapDot>)>,mut modal:Query<&mut Visibility,(With<UpgradePanel>,Without<ResultPanel>,Without<MapDot>)>,mut result:Query<&mut Visibility,(With<ResultPanel>,Without<UpgradePanel>,Without<MapDot>)>){
 let s=&g.sim;let active=s.tick<s.horn_until;
 for(l,mut t)in &mut labels{**t=match l{Label::Score=>format!("WAVE {}/5   {:02}:{:02} LEFT",s.stage,s.trip_left()/60,s.trip_left()%60),Label::Status=>format!("CAR {}  WPN {}  HP {}/100  {}",s.chassis.level+1,s.level+1,s.integrity,if active{"EXPOSED"}else if s.tick<s.flash_until{"HIGH BEAM"}else{"SAFE"}),Label::Event=>if s.flow.last_event=="GRIDLOCK BREAKER!"{s.flow.last_event.clone()}else if s.flow.combo>=2{format!("{}x COMBO",s.flow.combo)}else{let msg=s.message.clone();if msg.chars().count()>26{msg.chars().take(26).collect()}else{msg}},Label::Build=>format!("{} E:{} H:{} {}",s.weapon_name(),s.energy,s.heat,s.synergy_name()),Label::Chassis=>format!("{} | A{} E{} M{} H{} B{} | T{}",s.chassis.name(s.vehicle),s.chassis.ranks[0],s.chassis.ranks[1],s.chassis.ranks[2],s.chassis.ranks[3],s.chassis.ranks[4],s.chassis.mastery),Label::Route=>format!("SCRAP {}/{}  {}  T: {}",s.scrap,s.cost(),if g.auto_fire{"AUTO"}else{"MANUAL"},s.cars.iter().filter(|c|c.vulnerable(s.tick)).count()),Label::MapTitle=>format!("{}  {}/5",s.sector().name(),s.stage),Label::Gear(i)=>s.gear_slots().get(*i).map(|(x,r)|format!("{} {}",x.short(),r)).unwrap_or_else(||"+".into()),Label::Result=>format!("{} / GRADE {}",if s.won{"VICTORY"}else{"DEFEAT"},s.flow.grade(s.won)),Label::Summary=>format!("SCORE {}   COMBO {}\nFLOW {}   MEDALS {}/6\nCONTRACTS {}/5  CAR {} / WPN {}",s.flow.score,s.flow.best_combo,s.flow.released,s.flow.medal_count(s.won),s.contracts.completed,s.chassis.level+1,s.level+1),Label::RunMode=>format!("DUCHE / {}",s.challenge.name()),Label::Contract=>if s.contracts.rewarded{"COMPLETE / +350".into()}else{format!("{} {}/{}",s.contract().name(),s.contract_value().min(s.contract().target()),s.contract().target())},Label::Combo=>format!("{} PTS   {}x\nFLOW {} / BREAK {}",s.flow.score,s.flow.combo,s.flow.released,s.flow.breakers),Label::Traffic=>format!("{} | {}\nL {}   M {}   R {}\nNEXT {} / {}s",s.formation.name(),if s.stage==1{"OPEN"}else if s.signal_red(){"RED"}else{"GREEN"},s.lane_pressure(0),s.lane_pressure(1),s.lane_pressure(2),s.formation_next().name(),s.next_formation.saturating_sub(s.tick)/30),Label::UpgradeTitle=>if s.vehicle_upgrade_pending(){format!("VEHICLE LV {} / {} REROLLS",s.chassis.level+2,s.rerolls)}else{format!("WEAPON LV {} / {} REROLLS",s.level+1,s.rerolls)},Label::Pressure=>if s.checkpoint{format!("GATE  {}s  {}",60u64.saturating_sub(s.checkpoint_ticks/30),if s.boss_required()&&!s.boss_defeated{"BOSS"}else{"CLEAR WAVE"})}else{format!("PRESSURE {:.1} / {:.0}s",s.delay,s.difficulty.jam())}};}
 for mut n in &mut armor{n.width=Val::Px(312.*s.integrity as f32/100.);}
 for mut n in &mut delay{n.width=Val::Px(198.*(if s.checkpoint{s.checkpoint_ticks as f32/1800.}else{s.delay/s.difficulty.jam()}).clamp(0.,1.));}
 for mut v in &mut modal{*v=if !s.choices.is_empty()&&!s.ended&&!g.menu{Visibility::Visible}else{Visibility::Hidden};}
 for mut v in &mut result{*v=if s.ended{Visibility::Visible}else{Visibility::Hidden};}
 for mut n in &mut progress{n.width=Val::Px(220.*(s.pos/3250.).clamp(0.,1.));}
 for(d,mut n,mut bg,mut v)in &mut dots{let data=if d.0==0{Some((s.player_x,0.,cyan()))}else{s.cars.get(d.0-1).map(|c|(c.x,c.pos-s.pos,if c.vulnerable(s.tick){Color::srgb(1.,0.32,0.18)}else{Color::srgb(0.64,0.69,0.75)}))};if let Some((x,z,c))=data.filter(|(_,z,_)|*z>= -70.&&*z<=650.){n.left=Val::Px(29.+x*39.);n.top=Val::Px(143.-(z/650.*104.));bg.0=c;*v=Visibility::Visible;}else{*v=Visibility::Hidden;}}
}
