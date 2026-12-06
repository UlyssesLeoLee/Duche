//! Standalone Ice Breakout scene, launched by the shared garage or --ice.
// The simulation is authoritative locally; rendering never writes positions.
use bevy::{prelude::*,asset::RenderAssetUsages,mesh::Indices,render::{render_resource::PrimitiveTopology,view::window::screenshot::{Screenshot,save_to_disk}},camera::Hdr,post_process::bloom::Bloom,ui::{Pressed,GlobalZIndex},ui_widgets::Button,picking::{Pickable,hover::Hovered},window::PrimaryWindow};
use nemesis_core::ice::{self,World as Sim,Input as Drive,Role,V,Upgrade,R,H,SAFE,LIMIT,Result as Outcome};
use crate::{Art,make_art,car,part,shape,block,mat,glow,comic::{self,Skin},ink::InkMaterial};
#[derive(Resource)]struct Match{sim:Sim,role:Role,capture:bool,bot:bool,input:Drive,latched:[bool;4],choice:Option<usize>,frames:u32,captures:u8}
#[derive(Component)]struct Racer(usize);
#[derive(Component)]struct Orb(usize);
#[derive(Component)]struct Shield(usize);
#[derive(Component)]struct Trail(usize);
#[derive(Component)]struct Dot(usize);
#[derive(Component)]struct RowLabel(usize);
#[derive(Component)]struct Choice(usize);
#[derive(Component)]struct ChoiceText(usize);
#[derive(Component)]struct ChoiceIcon(usize);
#[derive(Component)]enum Hud{Score,Status,Result,Role,Skill(usize)}
#[derive(Component,Clone,Copy,PartialEq,Eq)]enum ButtonAction{Boost,Ram,Shield,Tow,Choice(usize),Restart}
#[derive(Component)]struct StickThumb;
pub fn run(){
 let role=std::env::args().find_map(|a|a.strip_prefix("--role=").and_then(|s|s.parse::<usize>().ok())).and_then(|i|Role::ALL.get(i).copied()).unwrap_or(Role::Ares);
 let capture=std::env::args().any(|a|a=="--ice-capture");let seed=if capture{37}else{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t|t.as_nanos()as u64).unwrap_or(37)};
 let assets=std::env::var("DUCHE_ASSETS").unwrap_or_else(|_|std::fs::canonicalize("assets").unwrap_or_else(|_|std::env::current_exe().unwrap_or_default().parent().unwrap_or(std::path::Path::new(".")).join("assets")).to_string_lossy().into_owned());
 App::new().insert_resource(ClearColor(Color::srgb(0.025,0.045,0.10))).insert_resource(Time::<Fixed>::from_hz(60.)).insert_resource(Match{sim:Sim::new(seed,role),role,capture,bot:capture,input:Drive::default(),latched:[false;4],choice:None,frames:0,captures:0})
 .add_plugins(DefaultPlugins.set(bevy::asset::AssetPlugin{file_path:assets,..default()}).set(WindowPlugin{primary_window:Some(Window{title:"DUCHE / ICE BREAKOUT 5V5".into(),resolution:(1280,720).into(),..default()}),..default()}))
 .add_plugins(MaterialPlugin::<InkMaterial>::default()).add_systems(Startup,(scene,ui)).add_systems(PreUpdate,(crate::ui_scale,read_input).chain()).add_systems(FixedUpdate,step).add_systems(Update,(comic::apply,visuals,hud,capture_frame).chain()).run();
}
fn ground_mesh()->Mesh{
 let mut p=vec![];let mut n=vec![];let mut uv=vec![];let mut ix=vec![];let seg=160usize;let rings=44usize;
 for k in 0..=rings{let r=LIMIT*k as f32/rings as f32;for j in 0..=seg{let a=j as f32/seg as f32*std::f32::consts::TAU;let v=V::new(r*a.cos(),r*a.sin());let g=ice::gradient(v);p.push([v.x,ice::height(v),v.z]);n.push(Vec3::new(-g.x,1.,-g.z).normalize().to_array());uv.push([v.x/84.+0.5,v.z/84.+0.5]);}}
 for k in 0..rings{for j in 0..seg{let a=(k*(seg+1)+j)as u32;let b=a+1;let c=a+(seg+1)as u32;let d=c+1;ix.extend([a,b,c,b,d,c]);}}
 Mesh::new(PrimitiveTopology::TriangleList,RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION,p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL,n).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0,uv).with_inserted_indices(Indices::U32(ix))
}
fn point(v:V,y:f32)->Vec3{Vec3::new(v.x,ice::height(v)+y,v.z)}
fn scene(mut cmd:Commands,mut meshes:ResMut<Assets<Mesh>>,mut ms:ResMut<Assets<StandardMaterial>>,mut inks:ResMut<Assets<InkMaterial>>,g:Res<Match>){
 let a=make_art(&mut meshes,&mut ms,&mut inks);
 cmd.spawn((Camera3d::default(),Projection::from(PerspectiveProjection{fov:0.85,..default()}),Hdr,Bloom::default(),Transform::from_xyz(0.,78.,54.).looking_at(Vec3::new(0.,7.,0.),Vec3::Y)));
 cmd.spawn((DirectionalLight{illuminance:19000.,shadow_maps_enabled:true,color:Color::srgb(0.72,0.85,1.),..default()},Transform::from_rotation(Quat::from_euler(EulerRot::XYZ,-0.9,-0.6,0.))));
 cmd.spawn((PointLight{intensity:220000.,range:70.,color:Color::srgb(0.15,0.45,1.),..default()},Transform::from_xyz(0.,18.,0.)));
 let ice=ms.add(StandardMaterial{base_color:Color::srgb(0.12,0.39,0.68),metallic:0.28,perceptual_roughness:0.24,..default()});
 cmd.spawn((Mesh3d(meshes.add(ground_mesh())),MeshMaterial3d(ice),Transform::IDENTITY));
 let light=glow(&mut ms,0.18,0.85,2.0);let stripe=mat(&mut ms,Color::srgb(0.20,0.49,0.73));let dark=mat(&mut ms,Color::srgb(0.055,0.12,0.22));let snow=mat(&mut ms,Color::srgb(0.55,0.76,0.9));let red=a.paint[3].clone();
 // Segmented markings conform to the same analytic surface; the entire rim is open.
 for j in 0..120{let ang=j as f32*std::f32::consts::TAU/120.;let u=V::new(ang.cos(),ang.sin());let tang=Vec3::new(-u.z,0.,u.x);
 for rad in [12.,20.,27.,30.2,SAFE]{let v=u*rad;let e=block(&mut cmd,&a,point(v,0.045),Vec3::new(0.12,0.045,rad*0.052),if rad>=30.{a.gold.clone()}else{stripe.clone()});cmd.entity(e).insert(Transform::from_translation(point(v,0.045)).with_rotation(Quat::from_rotation_arc(Vec3::Z,tang)).with_scale(Vec3::new(0.12,0.045,rad*0.052)));}
 if j%3==0{let v=u*(LIMIT+0.8);let e=block(&mut cmd,&a,point(v,0.8),Vec3::new(0.65,1.6,2.1),dark.clone());cmd.entity(e).insert(Transform::from_translation(point(v,0.8)).with_rotation(Quat::from_rotation_arc(Vec3::Z,tang)).with_scale(Vec3::new(0.65,1.6,2.1)));if j%12==0{block(&mut cmd,&a,point(v,4.2),Vec3::new(0.28,6.5,0.28),dark.clone());block(&mut cmd,&a,point(v,7.4),Vec3::new(2.7,0.65,0.55),a.white.clone());}}
 if j%5==0{let v=u*(LIMIT+5.);shape(&mut cmd,&a,meshes.add(Cone::new(0.5,1.)),point(v,1.7),Vec3::new(7.,8.+(j%7)as f32,7.),snow.clone());}
 }
 for (i,c) in g.sim.cars.iter().enumerate(){let root=car(&mut cmd,&a,point(c.p,0.),if c.team==0{a.blue.clone()}else{red.clone()},false,(c.role as u8)%5);cmd.entity(root).insert(Racer(i));if i==0{let marker=cmd.spawn((Mesh3d(a.ring.clone()),MeshMaterial3d(a.gold.clone()),Transform::from_xyz(0.,0.12,0.).with_scale(Vec3::new(1.55,0.10,2.15)))).id();cmd.entity(root).add_child(marker);}for x in [-0.7,0.7]{part(&mut cmd,&a,root,Vec3::new(x,0.76,2.1),Vec3::new(0.35,0.36,0.65),a.ink.clone(),true);part(&mut cmd,&a,root,Vec3::new(x,0.76,2.45),Vec3::new(0.26,0.23,0.10),if c.team==0{a.plasma.clone()}else{a.ember.clone()},false);}
 let e=cmd.spawn((Shield(i),Mesh3d(a.ring.clone()),MeshMaterial3d(light.clone()),Transform::IDENTITY,Visibility::Hidden)).id();cmd.entity(root).add_child(e);
 let e=cmd.spawn((Trail(i),Mesh3d(a.cube.clone()),MeshMaterial3d(if c.team==0{a.plasma.clone()}else{a.ember.clone()}),Transform::IDENTITY,Visibility::Hidden)).id();cmd.entity(root).add_child(e);
 }
 for(i,o)in g.sim.orbs.iter().enumerate(){let e=shape(&mut cmd,&a,a.cube.clone(),point(o.p,0.9),Vec3::splat(0.85),a.plasma.clone());cmd.entity(e).insert(Orb(i));}
 cmd.insert_resource(a);
}
fn label(cmd:&mut Commands,parent:Entity,key:Hud,size:f32,x:f32,y:f32){let e=comic::text(cmd,parent,"",size,Color::WHITE,comic::at(x,y));cmd.entity(e).insert(key);}
fn action(cmd:&mut Commands,assets:&AssetServer,a:ButtonAction,title:&str,img:&str,node:Node,skill:Option<usize>){let e=cmd.spawn((a,Button,Hovered::default(),node,GlobalZIndex(8),ImageNode::new(assets.load(img.to_owned())))).id();let t=comic::text(cmd,e,title,13.,Color::WHITE,Node{position_type:PositionType::Absolute,bottom:Val::Px(-12.),left:Val::Px(0.),right:Val::Px(0.),justify_content:JustifyContent::Center,..default()});if let Some(i)=skill{cmd.entity(t).insert(Hud::Skill(i));}}
fn ui(mut cmd:Commands,assets:Res<AssetServer>){
 let score=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Percent(30.),top:Val::Px(8.),width:Val::Percent(40.),height:Val::Px(77.),..default()},Skin::Gold);
 comic::text(&mut cmd,score,"ICE BREAKOUT / 5V5",24.,Color::srgb(0.77,0.94,1.),comic::at(22.,8.));label(&mut cmd,score,Hud::Score,20.,22.,40.);
 let map=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Px(12.),top:Val::Px(12.),width:Val::Px(180.),height:Val::Px(180.),..default()},Skin::Cyan);
 let disk=cmd.spawn((BackgroundColor(Color::srgb(0.13,0.29,0.43)),BorderColor::all(Color::srgb(0.85,0.7,0.3)),Node{position_type:PositionType::Absolute,left:Val::Px(14.),top:Val::Px(14.),width:Val::Px(152.),height:Val::Px(152.),border:UiRect::all(Val::Px(2.)),border_radius:BorderRadius::all(Val::Percent(50.)),..default()},Pickable::IGNORE)).id();
 cmd.entity(map).add_child(disk);for i in 0..10{let e=cmd.spawn((Dot(i),comic::rect(80.,80.,8.,8.),BackgroundColor(if i<5{Color::srgb(0.12,0.85,1.)}else{Color::srgb(1.,0.22,0.16)}),Pickable::IGNORE)).id();cmd.entity(map).add_child(e);}
 let roster=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,right:Val::Px(12.),top:Val::Px(12.),width:Val::Px(202.),height:Val::Px(240.),..default()},Skin::Steel);comic::text(&mut cmd,roster,"TEAM STATUS",17.,Color::WHITE,comic::at(12.,8.));
 for i in 0..10{let t=comic::text(&mut cmd,roster,"",12.,if i<5{Color::srgb(0.35,0.88,1.)}else{Color::srgb(1.,0.42,0.33)},comic::at(12.,35.+i as f32*19.));cmd.entity(t).insert(RowLabel(i));}
 let info=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Px(12.),top:Val::Px(202.),width:Val::Px(240.),height:Val::Px(90.),..default()},Skin::Cyan);
 comic::text(&mut cmd,info,"ALL FIVE OUT = WIN\nReturn to rescue your team.\nWASD / stick | Q E R Space",13.,Color::WHITE,comic::at(10.,12.));
 let status=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Percent(26.),bottom:Val::Px(12.),width:Val::Percent(46.),height:Val::Px(92.),..default()},Skin::Cyan);label(&mut cmd,status,Hud::Role,18.,16.,9.);label(&mut cmd,status,Hud::Status,16.,16.,39.);
 let base=cmd.spawn((ImageNode::new(assets.load("hud/joystick.png")),Node{position_type:PositionType::Absolute,left:Val::Px(20.),bottom:Val::Px(22.),width:Val::Px(176.),height:Val::Px(176.),..default()},Pickable::IGNORE)).id();
 let thumb=cmd.spawn((StickThumb,ImageNode::new(assets.load("hud/thumb.png")),comic::rect(54.,54.,68.,68.),Pickable::IGNORE)).id();cmd.entity(base).add_child(thumb);
 for(a,title,img,right,bottom,size,idx)in [(ButtonAction::Ram,"RAM","hud/fire.png",22.,40.,132.,1),(ButtonAction::Boost,"BOOST","hud/burst.png",166.,42.,88.,0),(ButtonAction::Shield,"SHIELD","hud/rail.png",116.,145.,88.,2),(ButtonAction::Tow,"TOW","hud/ultimate.png",20.,188.,90.,3)]{action(&mut cmd,&assets,a,title,img,Node{position_type:PositionType::Absolute,right:Val::Px(right),bottom:Val::Px(bottom),width:Val::Px(size),height:Val::Px(size),..default()},Some(idx));}
 for i in 0..3{let e=cmd.spawn((Choice(i),ButtonAction::Choice(i),Button,Hovered::default(),Skin::Gold,Visibility::Hidden,GlobalZIndex(10),Node{position_type:PositionType::Absolute,left:Val::Percent(25.+i as f32*16.2),bottom:Val::Px(112.),width:Val::Percent(15.6),height:Val::Px(83.),..default()})).id();let icon=cmd.spawn((ChoiceIcon(i),comic::icon(&assets,0),comic::rect(7.,13.,54.,54.),Pickable::IGNORE)).id();cmd.entity(e).add_child(icon);let t=comic::text(&mut cmd,e,"",12.,Color::WHITE,Node{position_type:PositionType::Absolute,left:Val::Px(66.),right:Val::Px(6.),top:Val::Px(11.),..default()});cmd.entity(t).insert(ChoiceText(i));}
 let result=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Percent(30.),top:Val::Percent(31.),width:Val::Percent(40.),height:Val::Px(200.),..default()},Skin::Gold);cmd.entity(result).insert((Visibility::Hidden,GlobalZIndex(20),EndPanel));label(&mut cmd,result,Hud::Result,30.,20.,18.);
 let b=cmd.spawn((ButtonAction::Restart,Button,Hovered::default(),Skin::Cyan,Node{position_type:PositionType::Absolute,left:Val::Percent(20.),bottom:Val::Px(12.),width:Val::Percent(60.),height:Val::Px(42.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,..default()})).id();cmd.entity(result).add_child(b);comic::text(&mut cmd,b,"REMATCH / F5",17.,Color::WHITE,Node::default());
}
#[derive(Component)]struct EndPanel;
fn read_input(mut g:ResMut<Match>,keys:Res<ButtonInput<KeyCode>>,mouse:Res<ButtonInput<MouseButton>>,touches:Res<Touches>,windows:Query<&Window,With<PrimaryWindow>>,scale:Res<bevy::ui::UiScale>,buttons:Query<(&ButtonAction,Has<Pressed>)>,mut thumb:Query<&mut Node,With<StickThumb>>,mut dragging:Local<bool>,mut prev:Local<[bool;4]>,mut prev_choice:Local<Option<usize>>,mut restart:Local<bool>){
 let Ok(w)=windows.single()else{return;};let center=Vec2::new(108.*scale.0,w.height()-110.*scale.0);if mouse.just_pressed(MouseButton::Left){*dragging=w.cursor_position().is_some_and(|p|p.distance(center)<88.*scale.0);}if !mouse.pressed(MouseButton::Left){*dragging=false;}let mut point=if *dragging{w.cursor_position()}else{None};if let Some(t)=touches.iter().find(|t|t.start_position().distance(center)<88.*scale.0){point=Some(t.position());}
 let mut d=point.map(|p|((p-center)/(58.*scale.0)).clamp_length_max(1.)).unwrap_or(Vec2::ZERO);d+=Vec2::new(keys.pressed(KeyCode::KeyD)as i32 as f32-keys.pressed(KeyCode::KeyA)as i32 as f32,keys.pressed(KeyCode::KeyS)as i32 as f32-keys.pressed(KeyCode::KeyW)as i32 as f32);d=d.clamp_length_max(1.);
 for mut n in &mut thumb{n.left=Val::Px(54.+d.x*48.);n.top=Val::Px(54.+d.y*48.);}g.input.drive=V::new(d.x,d.y);
 let held=|a|buttons.iter().any(|(b,p)|*b==a&&p);let now=[keys.pressed(KeyCode::KeyQ)||held(ButtonAction::Boost),keys.pressed(KeyCode::Space)||held(ButtonAction::Ram),keys.pressed(KeyCode::KeyE)||held(ButtonAction::Shield),keys.pressed(KeyCode::KeyR)||held(ButtonAction::Tow)];for i in 0..4{if now[i]&&!prev[i]{g.latched[i]=true;}}*prev=now;
 let choice=[KeyCode::Digit1,KeyCode::Digit2,KeyCode::Digit3].into_iter().enumerate().find(|(i,k)|keys.pressed(*k)||held(ButtonAction::Choice(*i))).map(|(i,_)|i);if choice.is_some()&&choice!=*prev_choice{g.choice=choice;}*prev_choice=choice;
 let reset=keys.pressed(KeyCode::F5)||held(ButtonAction::Restart);if reset&&!*restart&&g.sim.result.is_some(){g.sim=Sim::new(g.sim.seed.wrapping_add(1),g.role);g.latched=[false;4];g.choice=None;}*restart=reset;
}
fn step(mut g:ResMut<Match>){let mut inputs=std::array::from_fn(|i|g.sim.bot(i));if !g.bot{inputs[0]=Drive{drive:g.input.drive,boost:g.latched[0],ram:g.latched[1],shield:g.latched[2],tow:g.latched[3],choice:g.choice.take()};}g.latched=[false;4];g.sim.step(inputs);}
fn visuals(g:Res<Match>,mut cars:Query<(&Racer,&mut Transform),(Without<Orb>,Without<Shield>,Without<Trail>)>,mut orbs:Query<(&Orb,&mut Transform,&mut Visibility),(Without<Racer>,Without<Shield>,Without<Trail>)>,mut shields:Query<(&Shield,&mut Visibility,&mut Transform),(Without<Racer>,Without<Orb>,Without<Trail>)>,mut trails:Query<(&Trail,&mut Visibility,&mut Transform),(Without<Racer>,Without<Orb>,Without<Shield>)>){
 for(i,mut tr)in &mut cars{let c=&g.sim.cars[i.0];let slope=ice::gradient(c.p);let up=Vec3::new(-slope.x,1.,-slope.z).normalize();let dir=Vec3::new(c.heading.x,slope.dot(c.heading),c.heading.z).normalize_or_zero();*tr=Transform::from_translation(point(c.p,0.08)).looking_to(if dir.length_squared()>0.1{dir}else{Vec3::NEG_Z},up).with_scale(Vec3::splat(if i.0==0{1.05}else{0.92}));}
 for(o,mut tr,mut v)in &mut orbs{let orb=&g.sim.orbs[o.0];*v=if g.sim.tick>=orb.ready{Visibility::Visible}else{Visibility::Hidden};tr.rotation=Quat::from_euler(EulerRot::XYZ,0.45,g.sim.tick as f32*0.025,0.45);tr.translation=point(orb.p,0.9+(g.sim.tick as f32*0.06).sin()*0.15);}
 for(i,mut v,mut tr)in &mut shields{*v=if g.sim.cars[i.0].shield>0{Visibility::Inherited}else{Visibility::Hidden};*tr=Transform::from_xyz(0.,0.6,0.).with_scale(Vec3::new(1.6,0.2,2.2));}
 for(i,mut v,mut tr)in &mut trails{let c=&g.sim.cars[i.0];*v=if c.cd[0]>170&&c.v.len()>6.{Visibility::Inherited}else{Visibility::Hidden};*tr=Transform::from_xyz(0.,0.62,3.2).with_scale(Vec3::new(0.75,0.16,1.7));}
}
fn hud(g:Res<Match>,assets:Res<AssetServer>,mut labels:Query<(&Hud,&mut Text),(Without<RowLabel>,Without<ChoiceText>)>,mut rows:Query<(&RowLabel,&mut Text),(Without<Hud>,Without<ChoiceText>)>,mut choices:Query<(&Choice,&mut Visibility,&mut Skin),Without<EndPanel>>,mut texts:Query<(&ChoiceText,&mut Text),(Without<Hud>,Without<RowLabel>)>,mut icons:Query<(&ChoiceIcon,&mut ImageNode)>,mut dots:Query<(&Dot,&mut Node)>,mut end:Query<&mut Visibility,(With<EndPanel>,Without<Choice>)>){
 let s=&g.sim;let c=&s.cars[0];let n=s.counts();let names=["BOOST","RAM","SHIELD","TOW"];
 for(l,mut t)in &mut labels{**t=match l{Hud::Score=>format!("BLUE {}/5    {:02}:{:02}    RED {}/5",n[0],s.tick/3600,s.tick/60%60,n[1]),Hud::Role=>format!("{}  | CAR LV {}  SKILL LV {}",c.role.name(),c.car_level(),c.skill_level()),Hud::Status=>format!("HP {:03.0}  SPEED {:03.0} km/h  NITRO {:03.0}/{:.0}\n{}  | ASSISTS {}  | RETURNS {}",c.hp,c.v.len()*3.6,c.energy,c.capacity(),if c.outside{"OUT / RESCUE AVAILABLE"}else{"IN PIT"},c.assists,c.returns),Hud::Skill(i)=>if c.cd[*i]>0{format!("{} {:.1}s",names[*i],c.cd[*i]as f32/60.)}else{names[*i].into()},Hud::Result=>format!("{}\nBLUE {} / RED {}\nTEAM RESCUES {}",match s.result{Some(Outcome::Blue)=>"BLUE TEAM WINS",Some(Outcome::Red)=>"RED TEAM WINS",Some(Outcome::Draw)=>"SIMULTANEOUS DRAW",None=>""},n[0],n[1],s.rescues)};}
 for(i,mut t)in &mut rows{let r=&s.cars[i.0];**t=format!("{} {} {:3.0}% {}",if i.0==0{"YOU"}else{if i.0<5{"B"}else{"R"}},r.role.name(),r.hp,if r.outside{"OUT"}else{"IN"});}
 for(i,mut n)in &mut dots{let p=s.cars[i.0].p;n.left=Val::Px(86.+p.x/LIMIT*72.);n.top=Val::Px(86.+p.z/LIMIT*72.);}
 for(i,mut v,mut skin)in &mut choices{let u=c.choices.get(i.0);*v=if u.is_some()&&s.result.is_none(){Visibility::Visible}else{Visibility::Hidden};if let Some(u)=u{let want=if u.index()<4{Skin::Cyan}else{Skin::Violet};if *skin!=want{*skin=want;}}}
 for(i,mut t)in &mut texts{if let Some(u)=c.choices.get(i.0){**t=format!("[{}] {}\n{}\nRANK {} > {}",i.0+1,u.name(),u.detail(),c.ranks[u.index()],c.ranks[u.index()]+1);}}
 for(i,mut im)in &mut icons{if let Some(u)=c.choices.get(i.0){let index=match u{Upgrade::Engine=>1,Upgrade::Grip=>12,Upgrade::Mass=>0,Upgrade::Battery=>4,Upgrade::Boost=>16,Upgrade::Ram=>6,Upgrade::Shield=>13,Upgrade::Tow=>2};let next=comic::icon(&assets,index);if im.rect!=next.rect{*im=next;}}}
 for mut v in &mut end{*v=if s.result.is_some(){Visibility::Visible}else{Visibility::Hidden};}
}
fn capture_frame(mut cmd:Commands,mut g:ResMut<Match>){if !g.capture{return;}g.frames+=1;let thresholds=[45,100,180];if (g.captures as usize)<thresholds.len()&&g.frames>=thresholds[g.captures as usize]{g.captures+=1;let path=format!("screenshots/ice-{:02}.png",g.captures);cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(path));}}
