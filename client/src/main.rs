use bevy::{prelude::*, camera::Hdr, post_process::bloom::Bloom, render::view::window::screenshot::{Screenshot,save_to_disk}, render::render_resource::Face};
use nemesis_core::{World as Sim, Input,Rank,catalog::Vehicle};
mod garage;
mod ice_client;
mod ice_minimax;
mod ice_online;
mod ice_reflection;
mod ice_cars;
mod arsenal;
mod spectacle;
mod chassis_visual;
mod comic;
mod pause_ui;
mod announcer;
mod progress;
mod sound;
use nemesis_core::director::{Difficulty,Challenge};
mod controls;
mod ink;
mod streets;
mod zones;
mod world_hud;
use bevy::asset::AssetId;
use ink::{InkExtension,InkMaterial};
mod moba_hud;
use controls::{Control, setup_controls, update_controls};
use bevy::ui::Pressed;
use std::{collections::HashMap,io::{BufRead,BufReader,Write},net::TcpStream,time::Duration};
#[derive(Resource)]struct Game{sim:Sim,net:Option<BufReader<TcpStream>>,capture:bool,review:bool,clock:u64,last_tick:u64,menu:bool,paused:bool,garage_tab:u8,selected:Vehicle,auto_fire:bool,difficulty:Difficulty,challenge:Challenge}
#[derive(Component)]struct Traffic(u64);
#[derive(Component)]struct Player;
#[derive(Component)]struct Follow;
#[derive(Component)]struct RoadStrip(f32);
#[derive(Component)]struct Scrap(u64);
#[derive(Component)]struct Flash{life:f32,v:Vec3,expand:f32}
#[derive(Component)]struct HornRing;
#[derive(Component)]struct PlayerAura;
#[derive(Component)]struct HighBeam;
#[derive(Component)]struct Body;
#[derive(Resource)]struct Art{cube:Handle<Mesh>,sphere:Handle<Mesh>,ring:Handle<Mesh>,ink:Handle<StandardMaterial>,road:Handle<StandardMaterial>,yellow:Handle<StandardMaterial>,white:Handle<StandardMaterial>,blue:Handle<StandardMaterial>,red:Handle<StandardMaterial>,glass:Handle<StandardMaterial>,rubber:Handle<StandardMaterial>,gold:Handle<StandardMaterial>,flare:Handle<StandardMaterial>,smoke:Handle<StandardMaterial>,paint:Vec<Handle<StandardMaterial>>,outline:Handle<StandardMaterial>,tire:Handle<Mesh>,rim:Handle<Mesh>,cabin:Handle<Mesh>,barrel:Handle<Mesh>,chassis:Handle<Mesh>,hulls:Vec<Handle<Mesh>>,cabins:Vec<Handle<Mesh>>,green:Handle<StandardMaterial>,plasma:Handle<StandardMaterial>,ember:Handle<StandardMaterial>,violet:Handle<StandardMaterial>,toons:HashMap<AssetId<StandardMaterial>,Handle<InkMaterial>>}
fn main(){
 if std::env::args().any(|a|a=="--verify-install"){
  let exe=std::env::current_exe().expect("executable path");let root=exe.parent().expect("installation path");
  for asset in ["shaders/ink.wesl","shaders/ice_mirror.wesl","hud/joystick.png","ice/boost.png","audio/music-drive.wav","comic/icons.png"]{
   let path=root.join("assets").join(asset);
   if !std::fs::metadata(&path).is_ok_and(|m|m.is_file()&&m.len()>0){eprintln!("MISSING_ASSET {}",path.display());std::process::exit(1);}
  }
  println!("DUCHE_INSTALL_OK {}",env!("CARGO_PKG_VERSION"));return;
 }
 if std::env::args().any(|a|a=="--version"){println!("Duche {}",env!("CARGO_PKG_VERSION"));return;}
 if std::env::args().any(|a|a=="--ice"){ice_client::run();return;}
 let review_path=std::env::args().find_map(|a|a.strip_prefix("--review-state=").map(str::to_owned));let review_ui=std::env::args().find_map(|a|a.strip_prefix("--review-ui=").map(str::to_owned));let review=review_path.is_some()||review_ui.is_some();let capture=review||std::env::args().any(|s|s=="--capture");let initial=if let Some(path)=review_path{serde_json::from_slice::<Sim>(&std::fs::read(path).expect("review state")).expect("valid review state")}else{Sim::new(if capture{20261202}else{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t|t.as_nanos() as u64).unwrap_or(20261202)})};let size=std::env::args().find_map(|a|a.strip_prefix("--size=").and_then(|s|s.split_once('x')).and_then(|(w,h)|Some((w.parse::<u32>().ok()?,h.parse::<u32>().ok()?)))).unwrap_or((1280,720));let net=std::env::args().find_map(|a|a.strip_prefix("--server=").map(str::to_owned)).map(|a|{let s=TcpStream::connect(a).expect("connect");s.set_nodelay(true).unwrap();s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();BufReader::new(s)});
 App::new().insert_resource(ClearColor(Color::srgb(0.055,0.09,0.15))).insert_resource(Game{sim:initial,net,capture,review,clock:0,last_tick:0,menu:!capture||review_ui.as_deref()==Some("garage")||review_ui.as_deref()==Some("achievements"),paused:review_ui.as_deref()==Some("settings"),garage_tab:if review_ui.as_deref()==Some("achievements"){1}else{0},selected:Vehicle::Vanguard,auto_fire:true,difficulty:Difficulty::Standard,challenge:Challenge::None}).insert_resource(Time::<Fixed>::from_hz(30.))
 .add_plugins(DefaultPlugins.set(bevy::asset::AssetPlugin{file_path:std::env::var("DUCHE_ASSETS").unwrap_or_else(|_|{let local=std::path::Path::new("assets");if local.is_dir(){std::fs::canonicalize(local).unwrap_or_else(|_|local.to_path_buf()).to_string_lossy().into_owned()}else{std::env::current_exe().ok().and_then(|p|p.parent().map(|p|p.join("assets"))).unwrap_or_else(||local.to_path_buf()).to_string_lossy().into_owned()}}),..default()}).set(WindowPlugin{primary_window:Some(Window{title:"DUCHE / NEMESIS — HONK AT YOUR OWN RISK".into(),resolution:size.into(),..default()}),..default()}))
 .add_plugins(MaterialPlugin::<InkMaterial>::default()).init_resource::<controls::Drive>().insert_resource(progress::Profile::load(capture)).add_systems(Startup,(setup,setup_controls,moba_hud::setup,world_hud::setup,garage::setup,progress::setup,announcer::setup,sound::setup,pause_ui::setup)).add_systems(PreUpdate,(ui_scale,controls::drive).chain()).add_systems(Update,(toggle_auto,pause_ui::update,comic::apply).chain()).add_systems(FixedUpdate,step).add_systems(Update,(visuals,fx,moba_hud::update,update_controls,world_hud::update,garage::update,arsenal::update,chassis_visual::update,zones::update,progress::update,sound::update,announcer::update,capture_frames).chain()).run();
}
fn mat(ms:&mut Assets<StandardMaterial>,c:Color)->Handle<StandardMaterial>{ms.add(StandardMaterial{base_color:c,perceptual_roughness:0.8,metallic:0.05,..default()})}
fn glow(ms:&mut Assets<StandardMaterial>,r:f32,g:f32,b:f32)->Handle<StandardMaterial>{ms.add(StandardMaterial{base_color:Color::srgb(r.min(1.),g.min(1.),b.min(1.)),emissive:LinearRgba::rgb(r,g,b),unlit:true,..default()})}
fn shape(cmd:&mut Commands,a:&Art,mesh:Handle<Mesh>,p:Vec3,s:Vec3,m:Handle<StandardMaterial>)->Entity{let t=Transform::from_translation(p).with_scale(s);if let Some(ink)=a.toons.get(&m.id()){cmd.spawn((Mesh3d(mesh),MeshMaterial3d(ink.clone()),t)).id()}else{cmd.spawn((Mesh3d(mesh),MeshMaterial3d(m),t)).id()}}
fn block(cmd:&mut Commands,a:&Art,p:Vec3,s:Vec3,m:Handle<StandardMaterial>)->Entity{shape(cmd,a,a.cube.clone(),p,s,m)}
fn part(cmd:&mut Commands,a:&Art,parent:Entity,p:Vec3,s:Vec3,m:Handle<StandardMaterial>,outline:bool)->Entity{
 if outline{let e=block(cmd,a,p,s*1.045,a.outline.clone());cmd.entity(parent).add_child(e);}
 let e=block(cmd,a,p,s,m);cmd.entity(parent).add_child(e);e
}
fn sculpt(cmd:&mut Commands,a:&Art,parent:Entity,mesh:Handle<Mesh>,p:Vec3,s:Vec3,m:Handle<StandardMaterial>,rot:Quat,outline:bool)->Entity{
 if outline{let e=shape(cmd,a,mesh.clone(),p,s*1.045,a.outline.clone());cmd.entity(e).insert(Transform::from_translation(p).with_rotation(rot).with_scale(s*1.045));cmd.entity(parent).add_child(e);}
 let e=shape(cmd,a,mesh,p,s,m);cmd.entity(e).insert(Transform::from_translation(p).with_rotation(rot).with_scale(s));cmd.entity(parent).add_child(e);e
}
fn car(cmd:&mut Commands,a:&Art,p:Vec3,paint:Handle<StandardMaterial>,player:bool,variant:u8)->Entity{
 let root=cmd.spawn(Transform::from_translation(p)).id();let vi=variant as usize%5;
 let stretch=if player{1.03}else{[1.0,0.91,1.12,0.95,1.23][variant as usize%5]};let height=if player{0.88}else{[1.0,0.81,1.18,0.75,1.48][variant as usize%5]};
 sculpt(cmd,a,root,a.hulls[vi].clone(),Vec3::new(0.,0.64,0.),Vec3::new(2.28,0.96,4.36*stretch),paint.clone(),Quat::IDENTITY,true);
 for side in [-1.,1.]{for z in [-1.31,1.31]{sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(side*0.94,0.72,z*stretch),Vec3::new(0.46,0.58,1.04),paint.clone(),Quat::IDENTITY,true);}part(cmd,a,root,Vec3::new(side*1.06,0.67,0.),Vec3::new(0.09,0.13,1.9),a.ink.clone(),false);}
 let body=sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(0.,1.03,-1.13*stretch),Vec3::new(1.78,0.15,1.52*stretch),paint.clone(),Quat::from_rotation_x(-0.04),false);cmd.entity(body).insert(Body);
 sculpt(cmd,a,root,a.cabins[vi].clone(),Vec3::new(0.,1.31*height,0.14),Vec3::new(1.91,0.87*height,2.40*stretch),a.glass.clone(),Quat::IDENTITY,true);
 sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(0.,1.70*height,0.15),Vec3::new(1.45,0.105,1.13*stretch),paint.clone(),Quat::IDENTITY,true);
 for x in [-0.91,0.91]{part(cmd,a,root,Vec3::new(x,1.20,0.45),Vec3::new(0.07,0.63,0.13),a.ink.clone(),false);part(cmd,a,root,Vec3::new(x*1.12,0.92,-0.65),Vec3::new(0.25,0.20,0.34),paint.clone(),true);}
 for x in [-0.85,0.85]{for z in [-0.22,0.60]{part(cmd,a,root,Vec3::new(x,1.28*height,z*stretch),Vec3::new(0.055,0.27*height,0.075),paint.clone(),false);}part(cmd,a,root,Vec3::new(x*1.24,0.87,0.40),Vec3::new(0.07,0.065,0.43),a.ink.clone(),false);}
 part(cmd,a,root,Vec3::new(0.,0.76,-2.1*stretch),Vec3::new(0.9,0.32,0.08),a.ink.clone(),true);
 part(cmd,a,root,Vec3::new(0.,0.55,2.03),Vec3::new(2.12,0.28,0.18),a.ink.clone(),false);
 part(cmd,a,root,Vec3::new(0.,0.47,-2.06),Vec3::new(2.12,0.25,0.19),a.ink.clone(),false);
 for x in [-1.,1.]{for z in [-1.31,1.31]{sculpt(cmd,a,root,a.tire.clone(),Vec3::new(x,0.45,z*stretch),Vec3::ONE,a.rubber.clone(),Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),true);sculpt(cmd,a,root,a.rim.clone(),Vec3::new(x*1.16,0.45,z*stretch),Vec3::ONE,a.ink.clone(),Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),false);}
 part(cmd,a,root,Vec3::new(x*0.71,0.81,-2.12*stretch),Vec3::new(0.43,0.18,0.095),a.white.clone(),false);
 part(cmd,a,root,Vec3::new(x*0.74,0.81,2.12*stretch),Vec3::new(0.42,0.18,0.09),a.red.clone(),false);}
 part(cmd,a,root,Vec3::new(0.,0.64,2.18*stretch),Vec3::new(0.55,0.23,0.04),a.white.clone(),false);for x in [-0.62,0.62]{part(cmd,a,root,Vec3::new(x,0.39,2.14*stretch),Vec3::new(0.22,0.14,0.23),a.ink.clone(),false);}
 if player{for x in [-0.91,0.91]{for z in [-1.36,1.36]{sculpt(cmd,a,root,a.chassis.clone(),Vec3::new(x,0.91,z),Vec3::new(0.65,0.38,1.05),a.gold.clone(),Quat::IDENTITY,true);}part(cmd,a,root,Vec3::new(x*0.60,0.85,2.13),Vec3::new(0.29,0.24,0.30),a.blue.clone(),true);}
 part(cmd,a,root,Vec3::new(0.,1.8,0.32),Vec3::new(1.47,0.35,1.5),a.ink.clone(),true);
 part(cmd,a,root,Vec3::new(0.,2.08,0.2),Vec3::new(0.95,0.45,1.1),a.blue.clone(),true);
 // Weapon-specific parts are mounted by arsenal::update.
 for x in [-0.96,0.96]{part(cmd,a,root,Vec3::new(x,0.77,0.),Vec3::new(0.25,0.3,3.),a.gold.clone(),true);}
 }
 root
}
fn setup(mut cmd:Commands,mut meshes:ResMut<Assets<Mesh>>,mut ms:ResMut<Assets<StandardMaterial>>,mut inks:ResMut<Assets<InkMaterial>>){
 let a=make_art(&mut meshes,&mut ms,&mut inks);
 cmd.spawn((Camera3d::default(),Projection::from(PerspectiveProjection{fov:0.64,..default()}),Hdr,Bloom::default(),Transform::from_xyz(0.,23.,17.).looking_at(Vec3::new(0.,0.,-6.5),Vec3::Y),Follow));
 cmd.spawn((DirectionalLight{illuminance:15500.,shadow_maps_enabled:true,..default()},Transform::from_rotation(Quat::from_euler(EulerRot::XYZ,-0.86,-0.7,0.))));
 cmd.spawn((PointLight{intensity:50000.,range:38.,color:Color::srgb(0.15,0.55,1.),..default()},Transform::from_xyz(-13.,10.,-14.)));
 block(&mut cmd,&a,Vec3::new(0.,-0.33,-105.),Vec3::new(18.,0.5,270.),a.road.clone());
 streets::decorate(&mut cmd,&a,&mut ms,&mut meshes);
 zones::setup(&mut cmd,&a,&mut ms);
 for x in [-8.9,8.9]{block(&mut cmd,&a,Vec3::new(x,0.15,-100.),Vec3::new(0.55,0.44,260.),a.ink.clone());block(&mut cmd,&a,Vec3::new(x,0.41,-100.),Vec3::new(0.12,0.055,260.),a.yellow.clone());}
 for i in 0..30{let z=20.-i as f32*7.;for x in [-2.8,2.8]{let e=block(&mut cmd,&a,Vec3::new(x,0.01,z),Vec3::new(0.12,0.025,2.9),a.white.clone());cmd.entity(e).insert(RoadStrip(z));}
 } // Roadside decoration is generated in streets::decorate.
 let player=car(&mut cmd,&a,Vec3::ZERO,a.blue.clone(),true,0);cmd.entity(player).insert(Player);let e=cmd.spawn((Mesh3d(a.ring.clone()),MeshMaterial3d(a.green.clone()),Transform::from_xyz(0.,0.10,0.).with_scale(Vec3::new(1.72,0.14,2.18)),PlayerAura)).id();cmd.entity(player).add_child(e);
 for x in [-0.68,0.68]{let e=cmd.spawn((SpotLight{intensity:380000.,range:32.,outer_angle:0.33,inner_angle:0.20,color:Color::srgb(0.8,0.92,1.),..default()},Transform::from_xyz(x,0.83,-2.2).looking_to(Vec3::new(0.,-0.12,-1.),Vec3::Y),Visibility::Hidden,HighBeam)).id();cmd.entity(player).add_child(e);}
 let ring=cmd.spawn((Mesh3d(a.ring.clone()),MeshMaterial3d(a.gold.clone()),Transform::from_xyz(0.,0.17,0.).with_scale(Vec3::splat(2.4)),Visibility::Hidden,HornRing)).id();cmd.entity(player).add_child(ring);
 cmd.insert_resource(a);
}
fn step(keys:Res<ButtonInput<KeyCode>>,buttons:Query<(&Control,Has<Pressed>)>,drive:Res<controls::Drive>,mut game:ResMut<Game>,mut reroll_held:Local<bool>,mut action_held:Local<[bool;6]>,mut choice_held:Local<Option<usize>>){
 let held=|c:Control|buttons.iter().any(|(b,p)|*b==c&&p);
 if game.review{return;}if game.menu||game.paused{*action_held=[keys.pressed(KeyCode::KeyH)||held(Control::Horn),keys.pressed(KeyCode::KeyF)||held(Control::Flash),keys.pressed(KeyCode::KeyQ)||held(Control::Burst),keys.pressed(KeyCode::KeyE)||held(Control::Rail),keys.pressed(KeyCode::KeyR)||held(Control::Ultimate),keys.pressed(KeyCode::F5)||held(Control::Restart)];*choice_held=if keys.pressed(KeyCode::Digit1){Some(0)}else if keys.pressed(KeyCode::Digit2){Some(1)}else if keys.pressed(KeyCode::Digit3){Some(2)}else{None};*reroll_held=keys.pressed(KeyCode::KeyU);return;}game.clock+=1;let capture=game.capture;let t=game.clock;
 let reroll=held(Control::Reroll)||keys.pressed(KeyCode::KeyU);let reroll_edge=reroll&&!*reroll_held;*reroll_held=reroll;
 let mut input=Input{challenge:if game.sim.tick==0{Some(game.challenge)}else{None},reroll:reroll_edge,vehicle:if game.sim.tick==0{Some(game.selected)}else{None},difficulty:if game.sim.tick==0{Some(game.difficulty)}else{None},lane_delta:if keys.pressed(KeyCode::KeyA)||drive.x < -0.28{-1}else if keys.pressed(KeyCode::KeyD)||drive.x > 0.28{1}else{0},fire:game.auto_fire||keys.pressed(KeyCode::Space)||held(Control::Fire),horn:keys.pressed(KeyCode::KeyH)||held(Control::Horn),flash:keys.pressed(KeyCode::KeyF)||held(Control::Flash),burst:keys.pressed(KeyCode::KeyQ)||held(Control::Burst),rail:keys.pressed(KeyCode::KeyE)||held(Control::Rail),ultimate:keys.pressed(KeyCode::KeyR)||held(Control::Ultimate),throttle:if keys.pressed(KeyCode::KeyS)||drive.y > 0.28{-1}else if keys.pressed(KeyCode::KeyW)||drive.y < -0.28{1}else{0},restart:keys.pressed(KeyCode::F5)||held(Control::Restart),choice:if keys.pressed(KeyCode::Digit1)||held(Control::Upgrade1){Some(0)}else if keys.pressed(KeyCode::Digit2)||held(Control::Upgrade2){Some(1)}else if keys.pressed(KeyCode::Digit3)||held(Control::Upgrade3){Some(2)}else{None}};
 let choice=input.choice;input.choice=if choice.is_some()&&choice!=*choice_held{choice}else{None};*choice_held=choice;
 let now=[input.horn,input.flash,input.burst,input.rail,input.ultimate,input.restart];input.horn=now[0]&&!action_held[0];input.flash=now[1]&&!action_held[1];input.burst=now[2]&&!action_held[2];input.rail=now[3]&&!action_held[3];input.ultimate=now[4]&&!action_held[4];input.restart=now[5]&&!action_held[5];*action_held=now;
 if capture{input.fire=true;input.horn=(100..124).contains(&t);input.flash=(145..157).contains(&t);input.burst=(170..190).contains(&t);input.rail=(210..230).contains(&t);input.ultimate=(260..310).contains(&t);input.choice=Some(0);}
 if game.sim.ended&&input.restart{game.menu=true;}
 if let Some(net)=game.net.as_mut(){let mut line=serde_json::to_string(&input).unwrap();line.push('\n');let mut response=String::new();if net.get_mut().write_all(line.as_bytes()).is_ok()&&net.read_line(&mut response).is_ok(){if let Ok(sim)=serde_json::from_str::<Sim>(&response){game.sim=sim;}}}else{game.sim.step(input);}
}
fn toggle_auto(keys:Res<ButtonInput<KeyCode>>,buttons:Query<(&Control,Has<Pressed>)>,mut prior:Local<bool>,mut g:ResMut<Game>){if g.menu&&keys.just_pressed(KeyCode::KeyG){g.difficulty=match g.difficulty{Difficulty::Relaxed=>Difficulty::Standard,Difficulty::Standard=>Difficulty::Expert,Difficulty::Expert=>Difficulty::Relaxed};}let held=buttons.iter().any(|(c,p)|*c==Control::Auto&&p);if !g.menu&&!g.paused&&(keys.just_pressed(KeyCode::KeyT)||held&&!*prior){g.auto_fire=!g.auto_fire;}*prior=held;}
fn location(x:f32,pos:f32,base:f32)->Vec3{Vec3::new((x-1.)*5.6,0.,-(pos-base)*0.075)}
fn visuals(mut cmd:Commands,a:Res<Art>,mut game:ResMut<Game>,mut player:Query<&mut Transform,(With<Player>,Without<Traffic>,Without<Scrap>,Without<RoadStrip>,Without<Follow>)>,mut cars:Query<(Entity,&Traffic,&mut Transform),(Without<Player>,Without<Scrap>,Without<RoadStrip>,Without<Follow>)>,mut scraps:Query<(Entity,&Scrap,&mut Transform),(Without<Player>,Without<Traffic>,Without<RoadStrip>,Without<Follow>)>,mut road:Query<(&RoadStrip,&mut Transform),(Without<Player>,Without<Traffic>,Without<Scrap>,Without<Follow>)>,mut camera:Query<&mut Transform,(With<Follow>,Without<Player>,Without<Traffic>,Without<Scrap>,Without<RoadStrip>)>,mut ring:Query<(&mut Visibility,&mut Transform),(With<HornRing>,Without<HighBeam>,Without<Player>,Without<Traffic>,Without<Scrap>,Without<RoadStrip>,Without<Follow>)>,mut beams:Query<&mut Visibility,(With<HighBeam>,Without<HornRing>)>){
 let sim=&game.sim;let p=location(sim.player_x,sim.pos,sim.pos);
 for mut t in &mut player{t.translation=p;}
 let mut old:HashMap<u64,Entity>=HashMap::new();
 for(e,c,mut tr)in &mut cars{if let Some(s)=sim.cars.iter().find(|s|s.id==c.0){old.insert(c.0,e);tr.translation=location(s.x,s.pos,sim.pos);tr.rotation=Quat::from_rotation_y(if s.speed< -0.1{std::f32::consts::PI}else{(s.lane as f32-s.x)*0.35});
 // Red warning ring above currently vulnerable cars.
 }else{cmd.entity(e).despawn();}}
 for s in &sim.cars{if !old.contains_key(&s.id){let e=car(&mut cmd,&a,location(s.x,s.pos,sim.pos),a.paint[s.variant as usize%a.paint.len()].clone(),false,s.variant);cmd.entity(e).insert(Traffic(s.id));if s.rank==Rank::Boss{cmd.entity(e).insert(Transform::from_translation(location(s.x,s.pos,sim.pos)).with_scale(Vec3::new(1.24,1.25,1.15)));}else if s.rank==Rank::Elite{cmd.entity(e).insert(Transform::from_translation(location(s.x,s.pos,sim.pos)).with_scale(Vec3::splat(1.10)));}}
 if s.vulnerable(sim.tick)&&!sim.boss_shielded(s)&&game.last_tick!=sim.tick{let pos=location(s.x,s.pos,sim.pos)+Vec3::Y*0.12;cmd.spawn((Mesh3d(a.ring.clone()),MeshMaterial3d(a.red.clone()),Transform::from_translation(pos).with_scale(Vec3::new(2.3,0.13,2.3)),Flash{life:0.038,v:Vec3::ZERO,expand:0.}));}}
 let mut old=HashMap::new();for(e,s,mut tr)in &mut scraps{if let Some(q)=sim.parts.iter().find(|q|q.id==s.0){old.insert(s.0,e);tr.translation=location(q.lane as f32,q.pos,sim.pos)+Vec3::Y*0.7;tr.rotate_y(0.08);}else{cmd.entity(e).despawn();}}
 for q in &sim.parts{if !old.contains_key(&q.id){let e=block(&mut cmd,&a,location(q.lane as f32,q.pos,sim.pos)+Vec3::Y*0.7,Vec3::splat(0.7),a.gold.clone());cmd.entity(e).insert(Scrap(q.id));}}
 for (s,mut tr) in &mut road{tr.translation.z=(s.0+sim.pos*0.075+190.).rem_euclid(210.)-190.;}
 for (mut v,mut tr) in &mut ring{*v=if sim.tick<sim.horn_until{Visibility::Visible}else{Visibility::Hidden};tr.scale=Vec3::new(2.5+((sim.tick%12)as f32)*0.13,0.12,2.5+((sim.tick%12)as f32)*0.13);}
 for mut v in &mut beams{*v=if sim.tick<sim.flash_until{Visibility::Visible}else{Visibility::Hidden};}
 if game.last_tick!=sim.tick{
 for h in &sim.hits{let dst=location(h.x,h.pos,sim.pos)+Vec3::Y*0.9;let src=location(h.source_x,h.source_pos,sim.pos)+Vec3::new(0.,2.13,-1.8);spectacle::hit(&mut cmd,&a,src,dst,h);

 }
 }
 for mut tr in &mut camera{let x=p.x*0.24;*tr=Transform::from_xyz(x,23.,17.).looking_at(Vec3::new(x,0.,-6.5),Vec3::Y);}
 let tick=sim.tick;game.last_tick=tick;
}
fn ui_scale(windows:Query<&Window,With<bevy::window::PrimaryWindow>>,mut scale:ResMut<bevy::ui::UiScale>){if let Ok(w)=windows.single(){let s=(w.width()/1280.).min(w.height()/720.).clamp(0.4,1.7);if (scale.0-s).abs()>0.001{scale.0=s;}}}
fn fx(mut cmd:Commands,time:Res<Time>,g:Res<Game>,mut q:Query<(Entity,&mut Flash,&mut Transform,Option<&spectacle::Debris>)>){if g.review{return;}let dt=time.delta_secs().min(0.1);for(e,mut f,mut t,debris)in &mut q{f.life-=dt;if f.life<=0.{cmd.entity(e).despawn();continue;}if debris.is_some(){f.v.y-=10.*dt;t.rotate_local_z(5.*dt);}t.translation+=f.v*dt;if f.expand>0.{t.scale.x+=f.expand*dt;t.scale.z+=f.expand*dt;}}}
fn capture_frames(mut cmd:Commands,g:Res<Game>,mut seen:Local<u8>,mut frames:Local<u32>,mut last:Local<u32>){if !g.capture{return;}*frames+=1;if g.review{if *frames>=45&&*seen==0{*seen=1;let path=std::env::var("DUCHE_REVIEW_PNG").unwrap_or_else(|_|"screenshots/review.png".into());cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(path));}return;}if *frames<30||*frames<*last+12{return;}let i=*seen as usize;if i<4&&g.clock>=[100,125,180,295][i]{*seen+=1;*last=*frames;cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("screenshots/duche-{:02}.png",i+1)));}}

fn make_art(meshes:&mut Assets<Mesh>,ms:&mut Assets<StandardMaterial>,inks:&mut Assets<InkMaterial>)->Art{ let mut a=Art{toons:HashMap::new(),hulls:(0..5).map(|i|meshes.add(streets::shell(i,false))).collect(),cabins:(0..5).map(|i|meshes.add(streets::shell(i,true))).collect(),green:glow(ms,0.12,2.1,0.27),plasma:glow(ms,0.12,1.9,5.2),ember:glow(ms,4.8,0.38,0.025),violet:glow(ms,2.8,0.17,5.0),tire:meshes.add(Cylinder::new(0.46,0.36)),rim:meshes.add(Cylinder::new(0.28,0.08)),cabin:meshes.add(streets::beveled(0.72,0.58)),barrel:meshes.add(Cylinder::new(0.5,1.)),chassis:meshes.add(streets::beveled(0.90,0.85)),cube:meshes.add(Cuboid::new(1.,1.,1.)),sphere:meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),ring:meshes.add(Torus::new(0.8,1.0)),ink:mat(ms,Color::srgb(0.04,0.05,0.08)),road:mat(ms,Color::srgb(0.16,0.19,0.26)),yellow:glow(ms,1.6,0.9,0.17),white:glow(ms,2.1,2.5,2.7),blue:mat(ms,Color::srgb(0.04,0.64,0.82)),red:glow(ms,3.4,0.16,0.07),glass:ms.add(StandardMaterial{base_color:Color::srgb(0.045,0.075,0.13),perceptual_roughness:0.42,metallic:0.12,..default()}),rubber:mat(ms,Color::srgb(0.03,0.035,0.05)),gold:glow(ms,2.2,1.1,0.10),flare:glow(ms,6.,1.5,0.13),smoke:mat(ms,Color::srgb(0.22,0.13,0.26)),paint:[(0.69,0.28,0.075),(0.12,0.30,0.58),(0.58,0.57,0.53),(0.60,0.11,0.13),(0.21,0.37,0.32)].into_iter().map(|(r,g,b)|mat(ms,Color::srgb(r,g,b))).collect(),outline:ms.add(StandardMaterial{base_color:Color::srgb(0.018,0.02,0.035),unlit:true,cull_mode:Some(Face::Front),..default()})};
 for m in [&a.road,&a.ink,&a.blue,&a.glass,&a.rubber,&a.smoke].into_iter().chain(a.paint.iter()){if let Some(base)=ms.get(m){a.toons.insert(m.id(),inks.add(InkMaterial{base:base.clone(),extension:InkExtension{steps:6}}));}}
 a
}
