use bevy::{prelude::*, camera::Hdr, post_process::bloom::Bloom, render::view::window::screenshot::{Screenshot,save_to_disk}, render::render_resource::Face};
use nemesis_core::{World as Sim, Input};
mod controls;
use controls::{Control, setup_controls, update_controls};
use bevy::ui::Pressed;
use std::{collections::HashMap,io::{BufRead,BufReader,Write},net::TcpStream,time::Duration};
#[derive(Resource)]struct Game{sim:Sim,net:Option<BufReader<TcpStream>>,capture:bool,clock:u64,last_tick:u64}
#[derive(Component)]struct Traffic(u64);
#[derive(Component)]struct Player;
#[derive(Component)]struct Follow;
#[derive(Component)]struct Hud;
#[derive(Component)]struct RoadStrip(f32);
#[derive(Component)]struct Scrap(u64);
#[derive(Component)]struct Flash{life:f32,v:Vec3,expand:f32}
#[derive(Component)]struct HornRing;
#[derive(Component)]struct HighBeam;
#[derive(Component)]struct Body;
#[derive(Resource)]struct Art{cube:Handle<Mesh>,sphere:Handle<Mesh>,ring:Handle<Mesh>,ink:Handle<StandardMaterial>,road:Handle<StandardMaterial>,yellow:Handle<StandardMaterial>,white:Handle<StandardMaterial>,blue:Handle<StandardMaterial>,red:Handle<StandardMaterial>,glass:Handle<StandardMaterial>,rubber:Handle<StandardMaterial>,gold:Handle<StandardMaterial>,flare:Handle<StandardMaterial>,smoke:Handle<StandardMaterial>,paint:Vec<Handle<StandardMaterial>>,outline:Handle<StandardMaterial>}
fn main(){
 let capture=std::env::args().any(|s|s=="--capture");let net=std::env::args().find_map(|a|a.strip_prefix("--server=").map(str::to_owned)).map(|a|{let s=TcpStream::connect(a).expect("connect");s.set_nodelay(true).unwrap();s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();BufReader::new(s)});
 App::new().insert_resource(ClearColor(Color::srgb(0.055,0.09,0.15))).insert_resource(Game{sim:Sim::new(20261202),net,capture,clock:0,last_tick:0}).insert_resource(Time::<Fixed>::from_hz(30.))
 .add_plugins(DefaultPlugins.set(WindowPlugin{primary_window:Some(Window{title:"DUCHE / NEMESIS — HONK AT YOUR OWN RISK".into(),resolution:(1280,720).into(),..default()}),..default()}))
 .add_systems(Startup,(setup,setup_controls)).add_systems(FixedUpdate,step).add_systems(Update,(visuals,fx,hud,update_controls,capture_frames).chain()).run();
}
fn mat(ms:&mut Assets<StandardMaterial>,c:Color)->Handle<StandardMaterial>{ms.add(StandardMaterial{base_color:c,perceptual_roughness:0.8,metallic:0.05,..default()})}
fn glow(ms:&mut Assets<StandardMaterial>,r:f32,g:f32,b:f32)->Handle<StandardMaterial>{ms.add(StandardMaterial{base_color:Color::srgb(r.min(1.),g.min(1.),b.min(1.)),emissive:LinearRgba::rgb(r,g,b),unlit:true,..default()})}
fn block(cmd:&mut Commands,a:&Art,p:Vec3,s:Vec3,m:Handle<StandardMaterial>)->Entity{cmd.spawn((Mesh3d(a.cube.clone()),MeshMaterial3d(m),Transform::from_translation(p).with_scale(s))).id()}
fn part(cmd:&mut Commands,a:&Art,parent:Entity,p:Vec3,s:Vec3,m:Handle<StandardMaterial>,outline:bool)->Entity{
 if outline{let e=block(cmd,a,p,s*1.045,a.outline.clone());cmd.entity(parent).add_child(e);}
 let e=block(cmd,a,p,s,m);cmd.entity(parent).add_child(e);e
}
fn car(cmd:&mut Commands,a:&Art,p:Vec3,paint:Handle<StandardMaterial>,player:bool)->Entity{
 let root=cmd.spawn(Transform::from_translation(p)).id();
 part(cmd,a,root,Vec3::new(0.,0.58,0.),Vec3::new(2.03,0.77,4.12),paint.clone(),true);
 let body=part(cmd,a,root,Vec3::new(0.,0.99,-0.84),Vec3::new(1.94,0.25,1.77),paint.clone(),true);cmd.entity(body).insert(Body);
 part(cmd,a,root,Vec3::new(0.,1.23,0.48),Vec3::new(1.69,0.65,1.75),a.glass.clone(),true);
 part(cmd,a,root,Vec3::new(0.,1.61,0.53),Vec3::new(1.78,0.18,1.34),paint.clone(),true);
 part(cmd,a,root,Vec3::new(0.,0.55,2.03),Vec3::new(2.12,0.28,0.18),a.ink.clone(),false);
 part(cmd,a,root,Vec3::new(0.,0.47,-2.06),Vec3::new(2.12,0.25,0.19),a.ink.clone(),false);
 for x in [-1.,1.]{for z in [-1.31,1.31]{let wheel=cmd.spawn((Mesh3d(a.sphere.clone()),MeshMaterial3d(a.rubber.clone()),Transform::from_xyz(x,0.44,z).with_scale(Vec3::new(0.35,0.79,0.79)))).id();cmd.entity(root).add_child(wheel);part(cmd,a,root,Vec3::new(x*1.12,0.44,z),Vec3::new(0.13,0.37,0.37),a.ink.clone(),false);}
 part(cmd,a,root,Vec3::new(x*0.68,0.75,-2.07),Vec3::new(0.42,0.19,0.09),a.white.clone(),false);
 part(cmd,a,root,Vec3::new(x*0.73,0.77,2.08),Vec3::new(0.37,0.16,0.08),a.red.clone(),false);}
 if player{part(cmd,a,root,Vec3::new(0.,1.8,0.32),Vec3::new(1.47,0.35,1.5),a.ink.clone(),true);
 part(cmd,a,root,Vec3::new(0.,2.08,0.2),Vec3::new(0.95,0.45,1.1),a.blue.clone(),true);
 for x in [-0.29,0.29]{part(cmd,a,root,Vec3::new(x,2.13,-0.97),Vec3::new(0.25,0.28,1.83),a.ink.clone(),true);part(cmd,a,root,Vec3::new(x,2.13,-1.91),Vec3::new(0.35,0.36,0.39),a.gold.clone(),true);}
 for x in [-0.96,0.96]{part(cmd,a,root,Vec3::new(x,0.77,0.),Vec3::new(0.25,0.3,3.),a.gold.clone(),true);}
 }
 root
}
fn setup(mut cmd:Commands,mut meshes:ResMut<Assets<Mesh>>,mut ms:ResMut<Assets<StandardMaterial>>){
 let a=Art{cube:meshes.add(Cuboid::new(1.,1.,1.)),sphere:meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),ring:meshes.add(Torus::new(0.8,1.0)),ink:mat(&mut ms,Color::srgb(0.04,0.05,0.08)),road:mat(&mut ms,Color::srgb(0.16,0.19,0.26)),yellow:glow(&mut ms,1.6,0.9,0.17),white:glow(&mut ms,2.1,2.5,2.7),blue:mat(&mut ms,Color::srgb(0.04,0.64,0.82)),red:glow(&mut ms,3.4,0.16,0.07),glass:mat(&mut ms,Color::srgb(0.08,0.20,0.32)),rubber:mat(&mut ms,Color::srgb(0.03,0.035,0.05)),gold:glow(&mut ms,2.2,1.1,0.10),flare:glow(&mut ms,6.,1.5,0.13),smoke:mat(&mut ms,Color::srgb(0.22,0.13,0.26)),paint:[(0.78,0.47,0.2),(0.35,0.51,0.68),(0.66,0.66,0.52),(0.43,0.27,0.53),(0.46,0.64,0.57)].into_iter().map(|(r,g,b)|mat(&mut ms,Color::srgb(r,g,b))).collect(),outline:ms.add(StandardMaterial{base_color:Color::srgb(0.018,0.02,0.035),unlit:true,cull_mode:Some(Face::Front),..default()})};
 cmd.spawn((Camera3d::default(),Hdr,Bloom::default(),Transform::from_xyz(11.,21.,21.).looking_at(Vec3::new(0.,0.,-10.),Vec3::Y),Follow));
 cmd.spawn((DirectionalLight{illuminance:18000.,shadow_maps_enabled:true,..default()},Transform::from_rotation(Quat::from_euler(EulerRot::XYZ,-0.86,-0.7,0.))));
 cmd.spawn((PointLight{intensity:170000.,range:70.,color:Color::srgb(0.15,0.55,1.),..default()},Transform::from_xyz(-13.,10.,-14.)));
 block(&mut cmd,&a,Vec3::new(0.,-0.33,-105.),Vec3::new(18.,0.5,270.),a.road.clone());
 for x in [-8.9,8.9]{block(&mut cmd,&a,Vec3::new(x,0.15,-100.),Vec3::new(0.55,0.44,260.),a.ink.clone());block(&mut cmd,&a,Vec3::new(x,0.41,-100.),Vec3::new(0.12,0.055,260.),a.yellow.clone());}
 for i in 0..30{let z=20.-i as f32*7.;for x in [-2.8,2.8]{let e=block(&mut cmd,&a,Vec3::new(x,0.01,z),Vec3::new(0.12,0.025,2.9),a.white.clone());cmd.entity(e).insert(RoadStrip(z));}
 for side in [-1.,1.]{let h=4.+((i*13)%17) as f32;let x=side*(13.+(i%3) as f32*2.3);block(&mut cmd,&a,Vec3::new(x,h*0.5-0.3,z),Vec3::new(4.,h,5.8),a.ink.clone());for k in 0..(h as usize/2){block(&mut cmd,&a,Vec3::new(x-side*2.03,k as f32*2.+1.,z),Vec3::new(0.09,0.30,3.8),if i%3==0{a.gold.clone()}else{a.blue.clone()});}}}
 let player=car(&mut cmd,&a,Vec3::ZERO,a.blue.clone(),true);cmd.entity(player).insert(Player);
 for x in [-0.68,0.68]{let e=cmd.spawn((SpotLight{intensity:380000.,range:32.,outer_angle:0.33,inner_angle:0.20,color:Color::srgb(0.8,0.92,1.),..default()},Transform::from_xyz(x,0.83,-2.2),Visibility::Hidden,HighBeam)).id();cmd.entity(player).add_child(e);}
 let ring=cmd.spawn((Mesh3d(a.ring.clone()),MeshMaterial3d(a.gold.clone()),Transform::from_xyz(0.,0.17,0.).with_scale(Vec3::splat(2.4)),Visibility::Hidden,HornRing)).id();cmd.entity(player).add_child(ring);
 cmd.spawn((Text::new("DUCHE"),TextFont{font_size:bevy::text::FontSize::Px(24.),..default()},TextColor(Color::srgb(1.,0.9,0.7)),Node{position_type:PositionType::Absolute,left:Val::Px(22.),top:Val::Px(20.),..default()},Hud));
 cmd.insert_resource(a);
}
fn step(keys:Res<ButtonInput<KeyCode>>,buttons:Query<(&Control,Has<Pressed>)>,mut game:ResMut<Game>){
 let held=|c:Control|buttons.iter().any(|(b,p)|*b==c&&p);
 game.clock+=1;let capture=game.capture;let t=game.clock;
 let mut input=Input{lane_delta:if keys.pressed(KeyCode::KeyA)||held(Control::Left){-1}else if keys.pressed(KeyCode::KeyD)||held(Control::Right){1}else{0},fire:keys.pressed(KeyCode::Space)||held(Control::Fire),horn:keys.pressed(KeyCode::KeyH)||held(Control::Horn),flash:keys.pressed(KeyCode::KeyF)||held(Control::Flash),burst:keys.pressed(KeyCode::KeyQ)||held(Control::Burst),rail:keys.pressed(KeyCode::KeyE)||held(Control::Rail),throttle:if keys.pressed(KeyCode::KeyS)||held(Control::Brake){-1}else if keys.pressed(KeyCode::KeyW)||held(Control::Forward){1}else{0},restart:keys.just_pressed(KeyCode::KeyR),choice:if keys.just_pressed(KeyCode::Digit1)||held(Control::Upgrade1){Some(0)}else if keys.just_pressed(KeyCode::Digit2)||held(Control::Upgrade2){Some(1)}else if keys.just_pressed(KeyCode::Digit3)||held(Control::Upgrade3){Some(2)}else{None}};
 if capture{input.fire=true;input.horn=(100..124).contains(&t);input.flash=(145..157).contains(&t);input.burst=(170..190).contains(&t);input.rail=(210..230).contains(&t);input.choice=Some(0);}
 if let Some(net)=game.net.as_mut(){let mut line=serde_json::to_string(&input).unwrap();line.push('\n');let mut response=String::new();if net.get_mut().write_all(line.as_bytes()).is_ok()&&net.read_line(&mut response).is_ok(){if let Ok(sim)=serde_json::from_str::<Sim>(&response){game.sim=sim;}}}else{game.sim.step(input);}
}
fn location(x:f32,pos:f32,base:f32)->Vec3{Vec3::new((x-1.)*5.6,0.,-(pos-base)*0.075)}
fn visuals(mut cmd:Commands,a:Res<Art>,mut game:ResMut<Game>,mut player:Query<&mut Transform,(With<Player>,Without<Traffic>,Without<Scrap>,Without<RoadStrip>,Without<Follow>)>,mut cars:Query<(Entity,&Traffic,&mut Transform),(Without<Player>,Without<Scrap>,Without<RoadStrip>,Without<Follow>)>,mut scraps:Query<(Entity,&Scrap,&mut Transform),(Without<Player>,Without<Traffic>,Without<RoadStrip>,Without<Follow>)>,mut road:Query<(&RoadStrip,&mut Transform),(Without<Player>,Without<Traffic>,Without<Scrap>,Without<Follow>)>,mut camera:Query<&mut Transform,(With<Follow>,Without<Player>,Without<Traffic>,Without<Scrap>,Without<RoadStrip>)>,mut ring:Query<(&mut Visibility,&mut Transform),(With<HornRing>,Without<HighBeam>,Without<Player>,Without<Traffic>,Without<Scrap>,Without<RoadStrip>,Without<Follow>)>,mut beams:Query<&mut Visibility,(With<HighBeam>,Without<HornRing>)>){
 let sim=&game.sim;let p=location(sim.player_x,sim.pos,sim.pos);
 for mut t in &mut player{t.translation=p;}
 let mut old:HashMap<u64,Entity>=HashMap::new();
 for(e,c,mut tr)in &mut cars{if let Some(s)=sim.cars.iter().find(|s|s.id==c.0){old.insert(c.0,e);tr.translation=location(s.x,s.pos,sim.pos);tr.rotation=Quat::from_rotation_y(if s.speed< -0.1{std::f32::consts::PI}else{(s.lane as f32-s.x)*0.35});
 // Red warning ring above currently vulnerable cars.
 }else{cmd.entity(e).despawn();}}
 for s in &sim.cars{if !old.contains_key(&s.id){let e=car(&mut cmd,&a,location(s.x,s.pos,sim.pos),a.paint[s.variant as usize%a.paint.len()].clone(),false);cmd.entity(e).insert(Traffic(s.id));}
 if s.vulnerable(sim.tick)&&game.last_tick!=sim.tick{let pos=location(s.x,s.pos,sim.pos)+Vec3::Y*0.12;cmd.spawn((Mesh3d(a.ring.clone()),MeshMaterial3d(a.red.clone()),Transform::from_translation(pos).with_scale(Vec3::new(2.3,0.13,2.3)),Flash{life:0.038,v:Vec3::ZERO,expand:0.}));}}
 let mut old=HashMap::new();for(e,s,mut tr)in &mut scraps{if let Some(q)=sim.parts.iter().find(|q|q.id==s.0){old.insert(s.0,e);tr.translation=location(q.lane as f32,q.pos,sim.pos)+Vec3::Y*0.7;tr.rotate_y(0.08);}else{cmd.entity(e).despawn();}}
 for q in &sim.parts{if !old.contains_key(&q.id){let e=block(&mut cmd,&a,location(q.lane as f32,q.pos,sim.pos)+Vec3::Y*0.7,Vec3::splat(0.7),a.gold.clone());cmd.entity(e).insert(Scrap(q.id));}}
 for (s,mut tr) in &mut road{tr.translation.z=(s.0+sim.pos*0.075+190.).rem_euclid(210.)-190.;}
 for (mut v,mut tr) in &mut ring{*v=if sim.tick<sim.horn_until{Visibility::Visible}else{Visibility::Hidden};tr.scale=Vec3::new(2.5+((sim.tick%12)as f32)*0.13,0.12,2.5+((sim.tick%12)as f32)*0.13);}
 for mut v in &mut beams{*v=if sim.tick<sim.flash_until{Visibility::Visible}else{Visibility::Hidden};}
 if game.last_tick!=sim.tick{
 for h in &sim.hits{let dst=location(h.x,h.pos,sim.pos)+Vec3::Y*0.9;let src=location(h.source_x,h.source_pos,sim.pos)+Vec3::new(0.,2.13,-1.8);let delta=dst-src;
 let e=block(&mut cmd,&a,(src+dst)*0.5,Vec3::new(0.11,0.11,delta.length()),a.flare.clone());cmd.entity(e).insert((Transform::from_translation((src+dst)*0.5).with_rotation(Quat::from_rotation_arc(Vec3::Z,delta.normalize_or_zero())).with_scale(Vec3::new(0.11,0.11,delta.length())),Flash{life:0.18,v:Vec3::ZERO,expand:0.}));
 let burst=if h.killed{25}else{5};for i in 0..burst{let ang=i as f32*2.39996;let v=Vec3::new(ang.cos(),0.5+(i%4)as f32*0.55,ang.sin())*(if h.killed{7.}else{3.});let e=block(&mut cmd,&a,dst,Vec3::splat(0.16+(i%3)as f32*0.08),if i%4==0{a.ink.clone()}else{a.flare.clone()});cmd.entity(e).insert(Flash{life:0.42+(i%5)as f32*0.08,v,expand:0.1});}
 if h.killed{for scale in [1.,1.7]{cmd.spawn((Mesh3d(a.ring.clone()),MeshMaterial3d(a.flare.clone()),Transform::from_translation(dst-Vec3::Y*0.5).with_scale(Vec3::new(scale,0.09,scale)),Flash{life:0.55,v:Vec3::ZERO,expand:7.}));}cmd.spawn((PointLight{intensity:240000.,range:19.,color:Color::srgb(1.,0.3,0.04),..default()},Transform::from_translation(dst+Vec3::Y),Flash{life:0.23,v:Vec3::ZERO,expand:0.}));for i in 0..5{cmd.spawn((Mesh3d(a.sphere.clone()),MeshMaterial3d(a.smoke.clone()),Transform::from_translation(dst+Vec3::new(i as f32*0.2,0.3,0.)).with_scale(Vec3::splat(0.6)),Flash{life:0.8,v:Vec3::Y*(1.5+i as f32*0.15),expand:1.8}));}}
 }
 }
 for mut tr in &mut camera{let shake=if sim.hits.is_empty(){0.}else{0.2};*tr=Transform::from_xyz(10.+p.x*0.4+shake,18.,17.).looking_at(Vec3::new(p.x*0.3,0.,-10.),Vec3::Y);}
 let tick=sim.tick;game.last_tick=tick;
}
fn fx(mut cmd:Commands,time:Res<Time>,mut q:Query<(Entity,&mut Flash,&mut Transform)>){let dt=time.delta_secs().min(0.1);for(e,mut f,mut t)in &mut q{f.life-=dt;if f.life<=0.{cmd.entity(e).despawn();continue;}t.translation+=f.v*dt;if f.expand>0.{t.scale.x+=f.expand*dt;t.scale.z+=f.expand*dt;}}}
fn hud(g:Res<Game>,mut q:Query<&mut Text,With<Hud>>){let s=&g.sim;for mut text in &mut q{let horn=if s.tick<s.horn_until{"EXPOSED!"}else if s.tick<s.horn_ready{"COOLDOWN"}else{"READY"};let targets=s.cars.iter().filter(|c|c.vulnerable(s.tick)).count();let choices=s.choices.iter().enumerate().map(|(i,u)|format!("{}  {}",i+1,u.label())).collect::<Vec<_>>().join("\n");**text=format!("DUCHE / NEMESIS   •   SECTOR {} / 5\nARMOR {:03}     SCRAP {} / {}     KILLS {}\nHORN: {}     LIVE TARGETS: {}\n{}\nA / D MOVE  •  SPACE FIRE  •  Q / E SKILLS\n{}",s.stage,s.integrity,s.scrap,s.cost(),s.destroyed,horn,targets,s.message,choices);}}
fn capture_frames(mut cmd:Commands,g:Res<Game>,mut seen:Local<u8>,mut frames:Local<u32>,mut last:Local<u32>){if !g.capture{return;}*frames+=1;if *frames<30||*frames<*last+12{return;}let i=*seen as usize;if i<4&&g.clock>=[90,115,170,235][i]{*seen+=1;*last=*frames;cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("screenshots/duche-{:02}.png",i+1)));}}
