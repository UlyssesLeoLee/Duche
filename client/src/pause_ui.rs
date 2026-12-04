use bevy::{prelude::*,ui::Pressed,ui_widgets::Button,picking::{Pickable,hover::Hovered}};
use crate::{Game,comic::{self,Skin}};
#[derive(Component)]pub(crate) struct PauseRoot;
#[derive(Component)]pub(crate) struct PauseButton;
#[derive(Component)]pub(crate) struct ResumeButton;
pub(crate) fn setup(mut cmd:Commands){
 let b=cmd.spawn((PauseButton,Button,Hovered::default(),Skin::Steel,bevy::ui::GlobalZIndex(8),Node{position_type:PositionType::Absolute,left:Val::Px(317.),top:Val::Px(14.),width:Val::Px(88.),height:Val::Px(30.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,..default()})).id();comic::text(&mut cmd,b,"PAUSE",13.,Color::WHITE,Node::default());
 let root=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Percent(28.),top:Val::Percent(24.),width:Val::Percent(44.),height:Val::Percent(48.),..default()},Skin::Gold);cmd.entity(root).insert((PauseRoot,Visibility::Hidden,bevy::ui::GlobalZIndex(40)));
 comic::text(&mut cmd,root,"PIT STOP / PAUSED",33.,Color::srgb(1.,0.80,0.28),comic::at(26.,24.));
 comic::text(&mut cmd,root,"SIMULATION PAUSED\nSound: top-left SOUND button or M\nResume: button or Esc",19.,Color::WHITE,comic::at(26.,90.));
 let b=cmd.spawn((ResumeButton,Button,Hovered::default(),Skin::Cyan,Node{position_type:PositionType::Absolute,left:Val::Percent(23.),bottom:Val::Px(24.),width:Val::Percent(54.),height:Val::Px(58.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,..default()})).id();cmd.entity(root).add_child(b);comic::text(&mut cmd,b,"RESUME RUN",22.,Color::WHITE,Node::default());
}
pub(crate) fn update(mut g:ResMut<Game>,keys:Res<ButtonInput<KeyCode>>,button:Query<Has<Pressed>,With<PauseButton>>,resume:Query<Has<Pressed>,With<ResumeButton>>,mut previous:Local<bool>,mut root:Query<&mut Visibility,(With<PauseRoot>,Without<PauseButton>)>,mut toggle:Query<&mut Visibility,(With<PauseButton>,Without<PauseRoot>)>){let held=button.iter().any(|x|x)||resume.iter().any(|x|x);if !g.review&&!g.menu&&!g.sim.ended&&g.sim.choices.is_empty()&&(keys.just_pressed(KeyCode::Escape)||held&&!*previous){g.paused=!g.paused;}*previous=held;for mut v in &mut toggle{*v=if !g.menu&&!g.sim.ended&&g.sim.choices.is_empty()&&!g.paused{Visibility::Visible}else{Visibility::Hidden};}for mut v in &mut root{*v=if g.paused{Visibility::Visible}else{Visibility::Hidden};}}
