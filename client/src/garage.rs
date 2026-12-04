//! Solo loadout selection; team mode is a separate headless simulation for now.
use bevy::{prelude::*,text::FontSize,ui::Pressed,ui_widgets::Button,picking::{Pickable,hover::Hovered}};
use nemesis_core::catalog::Vehicle;
use crate::{Game,progress::Profile};
use nemesis_core::director::Challenge;
#[derive(Component)]pub(crate) struct Garage;
#[derive(Component)]pub(crate) struct Select(Vehicle);
#[derive(Component)]pub(crate) struct Launch;
#[derive(Component)]pub(crate) struct DifficultyButton;
#[derive(Component)]pub(crate) struct DifficultyText;
#[derive(Component)]pub(crate) struct ChallengeButton;
#[derive(Component)]pub(crate) struct ChallengeText;
#[derive(Component)]pub(crate) struct SelectedText;
fn txt(cmd:&mut Commands,p:Entity,s:&str,sz:f32,x:f32,y:f32)->Entity{let e=cmd.spawn((Text::new(s),TextFont{font_size:FontSize::Px(sz),..default()},TextColor(Color::srgb(1.,0.90,0.70)),Node{position_type:PositionType::Absolute,left:Val::Px(x),top:Val::Px(y),..default()},Pickable::IGNORE)).id();cmd.entity(p).add_child(e);e}
pub(crate) fn setup(mut cmd:Commands){
 let root=cmd.spawn((Garage,bevy::ui::GlobalZIndex(30),Node{position_type:PositionType::Absolute,left:Val::Percent(15.),top:Val::Percent(12.),width:Val::Percent(70.),height:Val::Percent(74.),border:UiRect::all(Val::Px(4.)),border_radius:BorderRadius::all(Val::Px(8.)),..default()},BackgroundColor(Color::srgb(0.035,0.07,0.12)),BorderColor::all(Color::srgb(0.9,0.66,0.23)))).id();
 txt(&mut cmd,root,"DUCHE  /  GARAGE",34.,25.,16.);
 txt(&mut cmd,root,"SOLO GRIDLOCK  •  CHOOSE YOUR VEHICLE",18.,25.,60.);
 let descriptions=["BALANCED / CANNON","FAST / AUTOCANNON","HEAVY / SHOTGUN","LONG RANGE / RAILGUN","SALVAGE / ARC"];
 for(i,v)in Vehicle::ALL.into_iter().enumerate(){let e=cmd.spawn((Select(v),Button,Hovered::default(),Node{position_type:PositionType::Absolute,left:Val::Percent(3.+i as f32*19.),top:Val::Percent(24.),width:Val::Percent(18.),height:Val::Percent(40.),border:UiRect::all(Val::Px(2.)),border_radius:BorderRadius::all(Val::Px(6.)),..default()},BackgroundColor(Color::srgb(0.10,0.20,0.28)),BorderColor::all(Color::srgb(0.48,0.56,0.65)))).id();cmd.entity(root).add_child(e);txt(&mut cmd,e,v.name(),14.,7.,12.);txt(&mut cmd,e,descriptions[i],11.,7.,42.);let(_,a,s,m)=v.stats();txt(&mut cmd,e,&format!("SPD {:.0}\nARMOR DMG {}%\nMAG {:.0}",s,a,m),13.,7.,77.);}
 let diff=cmd.spawn((DifficultyButton,Button,Hovered::default(),Node{position_type:PositionType::Absolute,left:Val::Px(24.),bottom:Val::Px(24.),width:Val::Px(220.),height:Val::Px(56.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,border:UiRect::all(Val::Px(2.)),..default()},BackgroundColor(Color::srgb(0.11,0.23,0.30)),BorderColor::all(Color::srgb(0.8,0.64,0.31)))).id();cmd.entity(root).add_child(diff);let dt=cmd.spawn((DifficultyText,Text::new("DIFFICULTY"),TextFont{font_size:FontSize::Px(16.),..default()},TextColor(Color::WHITE),Pickable::IGNORE)).id();cmd.entity(diff).add_child(dt);
 txt(&mut cmd,root,"DRIVE: STICK / WASD    ATTACK: ATK / SPACE    Q E R: SKILLS",13.,25.,302.);txt(&mut cmd,root,"NORMAL CARS ARE IMMUNE. HORN OPENS YOUR OWN EXPOSURE.",13.,25.,324.);
 let e=txt(&mut cmd,root,"",16.,25.,350.);cmd.entity(e).insert(SelectedText);
 let ch=cmd.spawn((ChallengeButton,Button,Hovered::default(),Node{position_type:PositionType::Absolute,left:Val::Px(260.),bottom:Val::Px(24.),width:Val::Px(230.),height:Val::Px(56.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,border:UiRect::all(Val::Px(2.)),..default()},BackgroundColor(Color::srgb(0.12,0.21,0.28)),BorderColor::all(Color::srgb(0.8,0.64,0.31)))).id();cmd.entity(root).add_child(ch);let ct=cmd.spawn((ChallengeText,Text::new("NORMAL ROUTE"),TextFont{font_size:FontSize::Px(13.),..default()},TextColor(Color::WHITE),Pickable::IGNORE)).id();cmd.entity(ch).add_child(ct);
 let launch=cmd.spawn((Launch,Button,Hovered::default(),Node{position_type:PositionType::Absolute,right:Val::Px(24.),bottom:Val::Px(24.),width:Val::Px(180.),height:Val::Px(56.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,border:UiRect::all(Val::Px(3.)),..default()},BackgroundColor(Color::srgb(0.56,0.20,0.05)),BorderColor::all(Color::srgb(1.,0.72,0.28)))).id();cmd.entity(root).add_child(launch);let t=cmd.spawn((Text::new("START RUN"),TextFont{font_size:FontSize::Px(20.),..default()},TextColor(Color::WHITE),Pickable::IGNORE)).id();cmd.entity(launch).add_child(t);
}
pub(crate) fn update(mut game:ResMut<Game>,keys:Res<ButtonInput<KeyCode>>,mut root:Query<&mut Visibility,With<Garage>>,mut options:Query<(&Select,Has<Pressed>,&mut BorderColor)>,launch:Query<Has<Pressed>,With<Launch>>,mut text:Query<&mut Text,(With<SelectedText>,Without<DifficultyText>,Without<ChallengeText>)>,diff:Query<Has<Pressed>,With<DifficultyButton>>,mut dt:Query<&mut Text,(With<DifficultyText>,Without<SelectedText>,Without<ChallengeText>)>,ch:Query<Has<Pressed>,With<ChallengeButton>>,mut ct:Query<&mut Text,(With<ChallengeText>,Without<SelectedText>,Without<DifficultyText>)>,profile:Res<Profile>,mut prior:Local<bool>,mut previous_ch:Local<bool>){
 let held=diff.iter().any(|x|x);if game.menu&&held&&!*prior{use nemesis_core::director::Difficulty;game.difficulty=match game.difficulty{Difficulty::Relaxed=>Difficulty::Standard,Difficulty::Standard=>Difficulty::Expert,Difficulty::Expert=>Difficulty::Relaxed};}*prior=held;for mut t in &mut dt{**t=format!("{} / CHANGE",game.difficulty.name());}
 let held_ch=ch.iter().any(|x|x);let wins=profile.n("wins");if game.menu&&held_ch&&!*previous_ch{game.challenge=match game.challenge{Challenge::None if wins>=1=>Challenge::Express,Challenge::Express if wins>=3=>Challenge::Iron,_=>Challenge::None};}*previous_ch=held_ch;for mut t in &mut ct{**t=if wins==0{"CHALLENGES / WIN TO UNLOCK".into()}else{format!("{} / {}% SCORE",game.challenge.name(),game.challenge.bonus())};}
 if game.menu{for(s,pressed,_)in &mut options{if pressed{game.selected=s.0;}}for(i,k)in [KeyCode::Digit1,KeyCode::Digit2,KeyCode::Digit3,KeyCode::Digit4,KeyCode::Digit5].into_iter().enumerate(){if keys.just_pressed(k){game.selected=Vehicle::ALL[i];}}if keys.just_pressed(KeyCode::Enter)||launch.iter().any(|p|p){game.menu=false;}}
 for mut v in &mut root{*v=if game.menu{Visibility::Visible}else{Visibility::Hidden};}
 for(s,_,mut b)in &mut options{b.set_all(if s.0==game.selected{Color::srgb(1.,0.73,0.26)}else{Color::srgb(0.40,0.51,0.60)});}
 for mut t in &mut text{**t=format!("SELECTED: {}  /  ENTER TO START",game.selected.name());}
}
