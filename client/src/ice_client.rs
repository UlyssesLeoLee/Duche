//! Standalone Ice Breakout scene, launched by the shared garage or --ice.
// The simulation is authoritative locally; rendering never writes positions.
use bevy::{prelude::*,asset::RenderAssetUsages,mesh::Indices,render::{render_resource::{PrimitiveTopology,Extent3d,TextureDimension,TextureFormat,TextureViewDescriptor,TextureViewDimension},view::window::screenshot::{Screenshot,save_to_disk}},camera::Hdr,light::{EnvironmentMapLight,Skybox},post_process::bloom::Bloom,ui::{Pressed,GlobalZIndex},ui_widgets::Button,picking::{Pickable,hover::Hovered},window::PrimaryWindow};
use nemesis_core::ice::{self,World as Sim,Input as Drive,Role,V,Upgrade,R,H,SAFE,LIMIT,Result as Outcome};
use crate::ice_online::Network;
use crate::ice_reflection::{IceMaterial,IceExtension,ReflectionData};
use crate::{make_art,shape,block,mat,glow,comic::{self,Skin},ink::InkMaterial};
#[derive(Resource)]struct Match{sim:Sim,role:Role,capture:bool,review:bool,bot:bool,input:Drive,latched:[bool;7],choice:Option<usize>,target:Option<usize>,extra:[bool;4],ping:bool,frames:u32,captures:u8}
#[derive(Component)]struct Racer(usize);
#[derive(Component)]struct BodyRole(Role);
#[derive(Resource)]struct TeamPaint([Handle<StandardMaterial>;2]);
#[derive(Component)]struct IceCamera;
#[derive(Resource)]struct Mirror(Handle<IceMaterial>);
#[derive(Component)]struct Exhaust(usize,f32);
#[derive(Component)]struct Plate(usize);
#[derive(Component)]struct PlateFill(usize);
#[derive(Component)]struct PlateLabel(usize);
#[derive(Component)]struct StatusFill(usize);
#[derive(Component)]struct Orb(usize);
#[derive(Component)]struct Shield(usize);
#[derive(Component)]struct Trail(usize);
#[derive(Component)]struct Dot(usize);
#[derive(Component)]struct RowLabel(usize);
#[derive(Component)]struct Choice(usize);
#[derive(Component)]struct ChoiceText(usize);
#[derive(Component)]struct ChoiceIcon(usize);
#[derive(Component)]enum Hud{Score,Status,Result,Role,Skill(usize),Gear,Supply(usize),Help,Network,Extra(usize),Target}
#[derive(Component,Clone,Copy,PartialEq,Eq)]enum ButtonAction{Boost,Ram,Shield,Tow,HostileTow,Repair,Nitro,Choice(usize),Select(usize),Extra(usize),Ping,Restart}
#[derive(Component)]struct StickThumb;
pub fn run(){
 let role=std::env::args().find_map(|a|a.strip_prefix("--role=").and_then(|s|s.parse::<usize>().ok())).and_then(|i|Role::ALL.get(i).copied()).unwrap_or(Role::Ares);
 let state=std::env::args().find_map(|a|a.strip_prefix("--ice-state=").map(str::to_owned));let review=state.is_some();let capture=review||std::env::args().any(|a|a=="--ice-capture");let seed=if capture{37}else{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t|t.as_nanos()as u64).unwrap_or(37)};
 let assets=std::env::var("DUCHE_ASSETS").unwrap_or_else(|_|std::fs::canonicalize("assets").unwrap_or_else(|_|std::env::current_exe().unwrap_or_default().parent().unwrap_or(std::path::Path::new(".")).join("assets")).to_string_lossy().into_owned());
 let mut app=App::new();if let Some(addr)=std::env::args().find_map(|a|a.strip_prefix("--online=").map(str::to_owned)){app.insert_resource(Network::launch(addr,role,std::env::args().any(|a|a=="--ranked")));}
 app.insert_resource(ClearColor(Color::srgb(0.025,0.045,0.10))).insert_resource(Time::<Fixed>::from_hz(60.)).insert_resource(Match{sim:state.map(|path|serde_json::from_slice::<Sim>(&std::fs::read(path).expect("ice replay file")).expect("ice replay state")).unwrap_or_else(||Sim::new(seed,role)),role,capture,review,bot:capture,input:Drive::default(),latched:[false;7],choice:None,target:None,extra:[false;4],ping:false,frames:0,captures:0})
 .add_plugins(DefaultPlugins.set(bevy::render::RenderPlugin{synchronous_pipeline_compilation:review,..default()}).set(bevy::asset::AssetPlugin{file_path:assets,..default()}).set(WindowPlugin{primary_window:Some(Window{title:"DUCHE / ICE BREAKOUT 5V5".into(),resolution:(1280,720).into(),..default()}),..default()}))
 .add_plugins((MaterialPlugin::<InkMaterial>::default(),MaterialPlugin::<IceMaterial>::default())).add_systems(Startup,(scene,ui)).add_systems(PreUpdate,(crate::ui_scale,read_input).chain()).add_systems(FixedUpdate,step).add_systems(Update,(comic::apply,refresh_bodies,visuals,mirror_update,exhaust_update,camera_follow,plates,hud,capture_frame).chain()).run();
}
fn ground_mesh()->Mesh{
 let mut p=vec![];let mut n=vec![];let mut uv=vec![];let mut ix=vec![];let seg=160usize;let rings=44usize;
 for k in 0..=rings{let r=if k<=36{R*k as f32/36.}else{R+(LIMIT-R)*(k-36)as f32/8.};for j in 0..=seg{let a=j as f32/seg as f32*std::f32::consts::TAU;let v=V::new(r*a.cos(),r*a.sin());let g=ice::gradient(v);p.push([v.x,ice::height(v),v.z]);n.push(Vec3::new(-g.x,1.,-g.z).normalize().to_array());uv.push([v.x/(2.*LIMIT)+0.5,v.z/(2.*LIMIT)+0.5]);}}
 for k in 0..rings{for j in 0..seg{let a=(k*(seg+1)+j)as u32;let b=a+1;let c=a+(seg+1)as u32;let d=c+1;ix.extend([a,b,c,b,d,c]);}}
 Mesh::new(PrimitiveTopology::TriangleList,RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION,p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL,n).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0,uv).with_inserted_indices(Indices::U32(ix))
}
fn point(v:V,y:f32)->Vec3{Vec3::new(v.x,ice::height(v)+y,v.z)}
// Original deterministic environment cubemap: dark sky, mountain skyline and stadium lights.
// Environment-map reflection is real PBR IBL, not screen-space reflection of moving vehicles.
fn environment(images:&mut Assets<Image>)->EnvironmentMapLight{
 let n=96u32;let mut bytes=Vec::with_capacity((n*n*6*4)as usize);
 for face in 0..6{for y in 0..n{for x in 0..n{let u=2.*(x as f32+0.5)/n as f32-1.;let v=2.*(y as f32+0.5)/n as f32-1.;let d=match face{0=>Vec3::new(1.,-v,-u),1=>Vec3::new(-1.,-v,u),2=>Vec3::new(u,1.,v),3=>Vec3::new(u,-1.,-v),4=>Vec3::new(u,-v,1.),_=>Vec3::new(-u,-v,-1.)}.normalize();
 let a=d.z.atan2(d.x);let horizon=0.045+0.075*(a*5.0).sin().abs()+0.055*(a*13.).cos().abs();let sky=d.y.max(0.);let mut col=Vec3::new(0.08,0.19,0.37)*(0.65+0.35*(1.-sky));
 if d.y<horizon{col=Vec3::new(0.14,0.27,0.43)*(0.7+0.3*(a*9.).sin().abs());}
 if d.y< -0.14{col=Vec3::new(0.06,0.12,0.24);}
 let light=((a*5.).cos().max(0.)).powi(90)*(-((d.y-0.13)/0.034).powi(2)).exp();col+=Vec3::new(0.88,0.94,1.)*light;
 let moon=d.dot(Vec3::new(-0.38,0.71,-0.59).normalize());col+=Vec3::new(0.82,0.91,1.)*((moon-0.997)*1000.).clamp(0.,1.);
 let hash=x.wrapping_mul(747796405)^y.wrapping_mul(2891336453)^(face as u32).wrapping_mul(1234567);if d.y>horizon&&(hash%877==0){col+=Vec3::splat(0.40);}
 for q in col.clamp(Vec3::ZERO,Vec3::ONE).to_array(){bytes.push((q*255.)as u8);}bytes.push(255);
 }}}
 let mut image=Image::new(Extent3d{width:n,height:n,depth_or_array_layers:6},TextureDimension::D2,bytes,TextureFormat::Rgba8UnormSrgb,RenderAssetUsages::default());
 image.texture_view_descriptor=Some(TextureViewDescriptor{dimension:Some(TextureViewDimension::Cube),..default()});
 let spec=images.add(image);
 let mut env=EnvironmentMapLight::hemispherical_gradient(images,Color::srgb(0.26,0.42,0.67),Color::srgb(0.48,0.66,0.86),Color::srgb(0.09,0.14,0.26));
 env.specular_map=spec;env.intensity=550.;env
}
fn ice_texture(images:&mut Assets<Image>)->Handle<Image>{
 let n=512u32;let mut bytes=Vec::with_capacity((n*n*4)as usize);
 for y in 0..n{for x in 0..n{let u=x as f32/n as f32;let v=y as f32/n as f32;let veins=(u*37.+(v*19.).sin()*0.18).sin().abs();let fine=(u*91.+v*63.+(v*18.).sin()*0.15).sin().abs();
 let hash=(x.wrapping_mul(2246822519)^y.wrapping_mul(3266489917)).wrapping_mul(668265263);let noise=(hash%100)as f32/100.;
 let streak=if veins<0.028{0.065}else{0.};let scrape=if fine<0.021&&noise>0.53{0.038}else{0.};let q=0.055*(u*15.+(v*8.).cos()).sin()+0.014*noise+streak+scrape;
 let col=Vec3::new(0.28,0.53,0.78)+Vec3::splat(q);for a in col.clamp(Vec3::ZERO,Vec3::ONE).to_array(){bytes.push((a*255.)as u8);}bytes.push(255);
 }}
 images.add(Image::new(Extent3d{width:n,height:n,depth_or_array_layers:1},TextureDimension::D2,bytes,TextureFormat::Rgba8UnormSrgb,RenderAssetUsages::default()))
}
fn scene(mut cmd:Commands,mut meshes:ResMut<Assets<Mesh>>,mut ms:ResMut<Assets<StandardMaterial>>,mut inks:ResMut<Assets<InkMaterial>>,mut images:ResMut<Assets<Image>>,mut mirrors:ResMut<Assets<IceMaterial>>,g:Res<Match>){
 let mut a=make_art(&mut meshes,&mut ms,&mut inks);
 let ice_cars=crate::ice_cars::IceCars::new(&mut meshes,&mut ms);
 // Ice racers use deeper saturated team paint and stronger cel transitions.
 let azure=mat(&mut ms,Color::srgb(0.035,0.40,0.83));let scarlet=mat(&mut ms,Color::srgb(0.83,0.075,0.075));
 for h in [&azure,&scarlet]{let mut base=ms.get(h).unwrap().clone();base.metallic=0.28;base.perceptual_roughness=0.24;a.toons.insert(h.id(),inks.add(InkMaterial{base,extension:crate::ink::InkExtension{steps:7}}));}
 let env=environment(&mut images);let sky=Skybox{image:Some(env.specular_map.clone()),brightness:680.,..default()};
 cmd.spawn((IceCamera,Camera3d::default(),Projection::from(PerspectiveProjection{fov:1.06,..default()}),Hdr,Bloom::default(),env,sky,Transform::from_xyz(0.,28.,32.).looking_at(Vec3::new(0.,4.,-5.),Vec3::Y)));
 cmd.spawn((DirectionalLight{illuminance:11500.,shadow_maps_enabled:false,color:Color::srgb(0.72,0.85,1.),..default()},Transform::from_rotation(Quat::from_euler(EulerRot::XYZ,-0.9,-0.6,0.))));
 cmd.spawn((PointLight{intensity:85000.,range:70.,color:Color::srgb(0.15,0.45,1.),..default()},Transform::from_xyz(0.,18.,0.)));
 let ice=mirrors.add(IceMaterial{base:StandardMaterial{base_color:Color::srgb(0.52,0.72,0.91),base_color_texture:Some(ice_texture(&mut images)),metallic:0.26,perceptual_roughness:0.065,reflectance:0.85,..default()},extension:IceExtension::default()});
 cmd.insert_resource(Mirror(ice.clone()));cmd.spawn((Mesh3d(meshes.add(ground_mesh())),MeshMaterial3d(ice),Transform::IDENTITY));
 let light=glow(&mut ms,0.18,0.85,2.0);let stripe=mat(&mut ms,Color::srgb(0.20,0.49,0.73));let dark=mat(&mut ms,Color::srgb(0.055,0.12,0.22));let snow=mat(&mut ms,Color::srgb(0.55,0.76,0.9));let red=scarlet;let deck=mat(&mut ms,Color::srgb(0.10,0.17,0.27));let rail=mat(&mut ms,Color::srgb(0.26,0.36,0.48));let banner_blue=mat(&mut ms,Color::srgb(0.07,0.19,0.47));let banner_red=mat(&mut ms,Color::srgb(0.45,0.06,0.12));
 let mountain=meshes.add(Cone::new(0.5,1.));
 // Segmented markings conform to the same analytic surface; the entire rim is open.
 for j in 0..120{let ang=j as f32*std::f32::consts::TAU/120.;let u=V::new(ang.cos(),ang.sin());let tang=Vec3::new(-u.z,0.,u.x);
 for rad in [23.,R+0.2,SAFE]{let v=u*rad;let e=block(&mut cmd,&a,point(v,0.045),Vec3::new(0.12,0.045,rad*0.052),if rad>=R{a.gold.clone()}else{stripe.clone()});cmd.entity(e).insert(Transform::from_translation(point(v,0.045)).with_rotation(Quat::from_rotation_arc(Vec3::Z,tang)).with_scale(Vec3::new(0.12,0.045,rad*0.052)));}
 if j%3==0{let v=u*(LIMIT+0.8);let e=block(&mut cmd,&a,point(v,0.8),Vec3::new(0.65,1.6,2.1),dark.clone());cmd.entity(e).insert(Transform::from_translation(point(v,0.8)).with_rotation(Quat::from_rotation_arc(Vec3::Z,tang)).with_scale(Vec3::new(0.65,1.6,2.1)));if j%12==0{block(&mut cmd,&a,point(v,4.2),Vec3::new(0.28,6.5,0.28),dark.clone());block(&mut cmd,&a,point(v,7.4),Vec3::new(2.7,0.65,0.55),a.white.clone());}}
 if j%10==0{let v=u*(LIMIT+23.);shape(&mut cmd,&a,mountain.clone(),point(v,1.),Vec3::new(27.,25.+(j%7)as f32*3.1,24.),deck.clone());shape(&mut cmd,&a,mountain.clone(),point(v,10.+(j%7)as f32*1.5),Vec3::new(14.,14.+(j%7)as f32*1.6,14.),snow.clone());}
 if j%12==0{let v=u*(LIMIT-0.8);cmd.spawn((PointLight{intensity:42000.,range:29.,color:Color::srgb(0.42,0.72,1.),..default()},Transform::from_translation(point(v,5.5))));}
 }
 // Continuous spectator deck outside the playable safety boundary; no obstruction on the rim.
 for j in 0..80{let angle=j as f32*std::f32::consts::TAU/80.;let u=V::new(angle.cos(),angle.sin());let tangent=Vec3::new(-u.z,0.,u.x);let rot=Quat::from_rotation_arc(Vec3::Z,tangent);
 for k in 0..3{let v=u*(LIMIT+1.6+k as f32*1.3);let e=block(&mut cmd,&a,point(v,0.35+k as f32*0.55),Vec3::new(1.4,0.72,3.7),if k%2==0{deck.clone()}else{rail.clone()});cmd.entity(e).insert(Transform::from_translation(point(v,0.35+k as f32*0.55)).with_rotation(rot).with_scale(Vec3::new(1.4,0.72,3.7)));}
 if j%8==0{let v=u*(LIMIT+3.3);for z in [-0.78,0.,0.78]{for y in [6.8,7.4]{let q=point(v,y)+tangent*z;let e=block(&mut cmd,&a,q,Vec3::new(0.40,0.48,0.64),a.white.clone());cmd.entity(e).insert(Transform::from_translation(q).with_rotation(rot).with_scale(Vec3::new(0.40,0.48,0.64)));}}}
 if j%4==0{let v=u*(LIMIT+4.8);let e=block(&mut cmd,&a,point(v,3.5),Vec3::new(0.12,3.1,2.5),if j%8==0{banner_blue.clone()}else{banner_red.clone()});cmd.entity(e).insert(Transform::from_translation(point(v,3.5)).with_rotation(rot).with_scale(Vec3::new(0.12,3.1,2.5)));}
 if j%8==0{for k in 0..3{let v=u*(R-2.8+k as f32*0.7);let n=ice::gradient(v);let up=Vec3::new(-n.x,1.,-n.z).normalize();for sign in [-1.,1.]{let f=Vec3::new(u.x,n.dot(u),u.z).normalize();let dir=(f+tangent*sign*0.65).normalize();let q=point(v,0.12)+tangent*sign*0.32;let e=block(&mut cmd,&a,q,Vec3::new(0.16,0.045,0.95),a.gold.clone());cmd.entity(e).insert(Transform::from_translation(q).looking_to(dir,up).with_scale(Vec3::new(0.16,0.045,0.95)));}}}
 }
 for (i,c) in g.sim.cars.iter().enumerate(){let root=cmd.spawn((Racer(i),Transform::IDENTITY,Visibility::Inherited)).id();let body=ice_cars.spawn(&mut cmd,&a,c.role,if c.team==0{azure.clone()}else{red.clone()},c.team==0,i==0);cmd.entity(body).insert(BodyRole(c.role));cmd.entity(root).add_child(body);if i==0{let marker=cmd.spawn((Mesh3d(meshes.add(Torus::new(1.72,1.76))),MeshMaterial3d(a.gold.clone()),Transform::from_xyz(0.,0.10,0.).with_scale(Vec3::new(1.,0.30,1.26)))).id();cmd.entity(root).add_child(marker);}
 let e=cmd.spawn((Shield(i),Mesh3d(a.ring.clone()),MeshMaterial3d(light.clone()),Transform::IDENTITY,Visibility::Hidden)).id();cmd.entity(root).add_child(e);
 for side in [-0.65,0.65]{let e=cmd.spawn((Exhaust(i,side),Mesh3d(mountain.clone()),MeshMaterial3d(if c.team==0{a.plasma.clone()}else{a.ember.clone()}),Transform::IDENTITY,Visibility::Hidden)).id();cmd.entity(root).add_child(e);}

 }
 for(i,o)in g.sim.orbs.iter().enumerate(){let crystal=meshes.add(Sphere::new(0.65).mesh().ico(0).unwrap());let e=shape(&mut cmd,&a,crystal,point(o.p,0.9),Vec3::new(1.,1.6,1.),a.plasma.clone());cmd.entity(e).insert(Orb(i));}
 cmd.insert_resource(ice_cars);cmd.insert_resource(TeamPaint([azure,red]));cmd.insert_resource(a);
}
fn label(cmd:&mut Commands,parent:Entity,key:Hud,size:f32,x:f32,y:f32){let e=comic::text(cmd,parent,"",size,Color::WHITE,comic::at(x,y));cmd.entity(e).insert(key);}
fn action(cmd:&mut Commands,assets:&AssetServer,a:ButtonAction,title:&str,img:&str,node:Node,skill:Option<usize>){let e=cmd.spawn((a,Button,Hovered::default(),node,GlobalZIndex(8),ImageNode::new(assets.load(img.to_owned())))).id();let t=comic::text(cmd,e,title,13.,Color::WHITE,Node{position_type:PositionType::Absolute,bottom:Val::Px(-12.),left:Val::Px(0.),right:Val::Px(0.),justify_content:JustifyContent::Center,..default()});if let Some(i)=skill{cmd.entity(t).insert(Hud::Skill(i));}}
fn ui(mut cmd:Commands,assets:Res<AssetServer>){
 let score=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Percent(30.),top:Val::Px(8.),width:Val::Percent(40.),height:Val::Px(77.),..default()},Skin::Gold);
 comic::text(&mut cmd,score,"ICE BREAKOUT / 5V5",24.,Color::srgb(0.77,0.94,1.),comic::at(22.,8.));label(&mut cmd,score,Hud::Score,20.,22.,36.);label(&mut cmd,score,Hud::Network,10.,22.,61.);
 let map=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Px(12.),top:Val::Px(12.),width:Val::Px(180.),height:Val::Px(180.),..default()},Skin::Cyan);
 let disk=cmd.spawn((BackgroundColor(Color::srgb(0.13,0.29,0.43)),BorderColor::all(Color::srgb(0.85,0.7,0.3)),Node{position_type:PositionType::Absolute,left:Val::Px(14.),top:Val::Px(14.),width:Val::Px(152.),height:Val::Px(152.),border:UiRect::all(Val::Px(2.)),border_radius:BorderRadius::all(Val::Percent(50.)),..default()},Pickable::IGNORE)).id();
 cmd.entity(map).add_child(disk);for (r,col) in [(R,Color::srgb(0.48,0.73,0.92)),(SAFE,Color::srgb(0.91,0.73,0.28))]{let size=144.*r/LIMIT;let e=cmd.spawn((Node{position_type:PositionType::Absolute,left:Val::Px(90.-size/2.),top:Val::Px(90.-size/2.),width:Val::Px(size),height:Val::Px(size),border:UiRect::all(Val::Px(1.)),border_radius:BorderRadius::all(Val::Percent(50.)),..default()},BorderColor::all(col),Pickable::IGNORE)).id();cmd.entity(map).add_child(e);}for i in 0..10{let e=cmd.spawn((Dot(i),comic::rect(80.,80.,8.,8.),BackgroundColor(if i<5{Color::srgb(0.12,0.85,1.)}else{Color::srgb(1.,0.22,0.16)}),Pickable::IGNORE)).id();cmd.entity(map).add_child(e);}
 let roster=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,right:Val::Px(12.),top:Val::Px(12.),width:Val::Px(202.),height:Val::Px(240.),..default()},Skin::Steel);comic::text(&mut cmd,roster,"TEAM STATUS",17.,Color::WHITE,comic::at(12.,8.));
 for i in 0..10{let t=comic::text(&mut cmd,roster,"",12.,if i<5{Color::srgb(0.35,0.88,1.)}else{Color::srgb(1.,0.42,0.33)},comic::at(12.,35.+i as f32*19.));cmd.entity(t).insert(RowLabel(i));if i>0{let e=cmd.spawn((ButtonAction::Select(i),Button,Hovered::default(),GlobalZIndex(9),Node{position_type:PositionType::Absolute,left:Val::Px(4.),top:Val::Px(32.+i as f32*19.),width:Val::Px(194.),height:Val::Px(19.),..default()},BackgroundColor(Color::NONE))).id();cmd.entity(roster).add_child(e);}}
 let info=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Px(12.),top:Val::Px(202.),width:Val::Px(240.),height:Val::Px(90.),..default()},Skin::Cyan);
 comic::text(&mut cmd,info,"ALL FIVE OUT = WIN",13.,Color::WHITE,comic::at(10.,9.));label(&mut cmd,info,Hud::Help,12.,10.,35.);label(&mut cmd,info,Hud::Target,10.,10.,68.);
 let status=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Percent(26.),bottom:Val::Px(12.),width:Val::Percent(46.),height:Val::Px(92.),..default()},Skin::Cyan);label(&mut cmd,status,Hud::Role,16.,16.,7.);label(&mut cmd,status,Hud::Gear,11.,16.,23.);label(&mut cmd,status,Hud::Status,12.,16.,38.);
 for (i,col) in [(0,Color::srgb(0.30,0.89,0.49)),(1,Color::srgb(0.20,0.72,1.)),(2,Color::srgb(1.,0.72,0.18))]{let back=cmd.spawn((comic::rect(16.+i as f32*174.,75.,164.,7.),BackgroundColor(Color::srgb(0.05,0.09,0.14)),Pickable::IGNORE)).id();cmd.entity(status).add_child(back);let fill=cmd.spawn((StatusFill(i),comic::rect(0.,0.,164.,7.),BackgroundColor(col),Pickable::IGNORE)).id();cmd.entity(back).add_child(fill);}
 let base=cmd.spawn((ImageNode::new(assets.load("hud/joystick.png")),Node{position_type:PositionType::Absolute,left:Val::Px(20.),bottom:Val::Px(22.),width:Val::Px(176.),height:Val::Px(176.),..default()},Pickable::IGNORE)).id();
 let thumb=cmd.spawn((StickThumb,ImageNode::new(assets.load("hud/thumb.png")),comic::rect(54.,54.,68.,68.),Pickable::IGNORE)).id();cmd.entity(base).add_child(thumb);
 for(a,title,img,right,bottom,size,idx)in [(ButtonAction::Ram,"RAM","ice/ram.png",22.,40.,132.,1),(ButtonAction::Boost,"BOOST","ice/boost.png",166.,42.,88.,0),(ButtonAction::Shield,"SHIELD","ice/shield.png",116.,145.,88.,2),(ButtonAction::Tow,"TOW","ice/tow.png",20.,188.,90.,3)]{action(&mut cmd,&assets,a,title,img,Node{position_type:PositionType::Absolute,right:Val::Px(right),bottom:Val::Px(bottom),width:Val::Px(size),height:Val::Px(size),..default()},Some(idx));}
 for (i,a,key,icon) in [(0,ButtonAction::HostileTow,"F PULL",2),(1,ButtonAction::Repair,"C REPAIR",13),(2,ButtonAction::Nitro,"V NITRO",4)]{let e=cmd.spawn((a,Button,Hovered::default(),Skin::Steel,GlobalZIndex(8),Node{position_type:PositionType::Absolute,left:Val::Px(12.+i as f32*80.),top:Val::Px(298.),width:Val::Px(76.),height:Val::Px(58.),..default()})).id();let img=cmd.spawn((comic::icon(&assets,icon),comic::rect(23.,3.,30.,30.),Pickable::IGNORE)).id();cmd.entity(e).add_child(img);let t=comic::text(&mut cmd,e,key,10.,Color::WHITE,comic::at(5.,36.));cmd.entity(t).insert(Hud::Supply(i));}
 for (i,key,icon) in [(0,"Z GRIP",12),(1,"X CLEANSE",13),(2,"B SHARE",4),(3,"N SMOKE",16),(4,"G HELP",17)]{let e=cmd.spawn((if i==4{ButtonAction::Ping}else{ButtonAction::Extra(i)},Button,Hovered::default(),Skin::Steel,GlobalZIndex(8),Node{position_type:PositionType::Absolute,left:Val::Px(12.+(i%3)as f32*80.),top:Val::Px(361.+(i/3)as f32*58.),width:Val::Px(76.),height:Val::Px(54.),..default()})).id();let img=cmd.spawn((comic::icon(&assets,icon),comic::rect(23.,2.,28.,28.),Pickable::IGNORE)).id();cmd.entity(e).add_child(img);let t=comic::text(&mut cmd,e,key,10.,Color::WHITE,comic::at(5.,32.));cmd.entity(t).insert(Hud::Extra(i));}
 for i in 0..10{let e=cmd.spawn((Plate(i),Node{position_type:PositionType::Absolute,width:Val::Px(48.),height:Val::Px(8.),border:UiRect::all(Val::Px(1.5)),..default()},BackgroundColor(Color::srgb(0.035,0.07,0.12)),BorderColor::all(Color::srgb(0.02,0.04,0.07)),Pickable::IGNORE,GlobalZIndex(2))).id();let fill=cmd.spawn((PlateFill(i),Node{position_type:PositionType::Absolute,width:Val::Px(45.),height:Val::Px(5.),..default()},BackgroundColor(if i<5{Color::srgb(0.18,0.86,1.)}else{Color::srgb(1.,0.30,0.22)}),Pickable::IGNORE)).id();cmd.entity(e).add_child(fill);let t=comic::text(&mut cmd,e,"",10.,Color::WHITE,Node{position_type:PositionType::Absolute,top:Val::Px(-16.),..default()});cmd.entity(t).insert(PlateLabel(i));}
 for i in 0..3{let e=cmd.spawn((Choice(i),ButtonAction::Choice(i),Button,Hovered::default(),Skin::Gold,Visibility::Hidden,GlobalZIndex(10),Node{position_type:PositionType::Absolute,left:Val::Percent(25.+i as f32*16.2),bottom:Val::Px(112.),width:Val::Percent(15.6),height:Val::Px(83.),..default()})).id();let icon=cmd.spawn((ChoiceIcon(i),comic::icon(&assets,0),comic::rect(7.,13.,54.,54.),Pickable::IGNORE)).id();cmd.entity(e).add_child(icon);let t=comic::text(&mut cmd,e,"",12.,Color::WHITE,Node{position_type:PositionType::Absolute,left:Val::Px(66.),right:Val::Px(6.),top:Val::Px(11.),..default()});cmd.entity(t).insert(ChoiceText(i));}
 let result=comic::frame(&mut cmd,Node{position_type:PositionType::Absolute,left:Val::Percent(30.),top:Val::Percent(31.),width:Val::Percent(40.),height:Val::Px(200.),..default()},Skin::Gold);cmd.entity(result).insert((Visibility::Hidden,GlobalZIndex(20),EndPanel));label(&mut cmd,result,Hud::Result,30.,20.,18.);
 let b=cmd.spawn((ButtonAction::Restart,Button,Hovered::default(),Skin::Cyan,Node{position_type:PositionType::Absolute,left:Val::Percent(20.),bottom:Val::Px(12.),width:Val::Percent(60.),height:Val::Px(42.),justify_content:JustifyContent::Center,align_items:AlignItems::Center,..default()})).id();cmd.entity(result).add_child(b);comic::text(&mut cmd,b,"REMATCH / F5",15.,Color::WHITE,Node::default());
}
#[derive(Component)]struct EndPanel;
fn read_input(mut g:ResMut<Match>,keys:Res<ButtonInput<KeyCode>>,mouse:Res<ButtonInput<MouseButton>>,touches:Res<Touches>,windows:Query<&Window,With<PrimaryWindow>>,scale:Res<bevy::ui::UiScale>,buttons:Query<(&ButtonAction,Has<Pressed>)>,mut thumb:Query<&mut Node,With<StickThumb>>,mut dragging:Local<bool>,mut prev:Local<[bool;7]>,mut prev_choice:Local<Option<usize>>,mut restart:Local<bool>,mut previous_extra:Local<[bool;5]>,mut previous_target:Local<Option<usize>>,net:Option<Res<Network>>){
 let Ok(w)=windows.single()else{return;};let center=Vec2::new(108.*scale.0,w.height()-110.*scale.0);if mouse.just_pressed(MouseButton::Left){*dragging=w.cursor_position().is_some_and(|p|p.distance(center)<88.*scale.0);}if !mouse.pressed(MouseButton::Left){*dragging=false;}let mut point=if *dragging{w.cursor_position()}else{None};if let Some(t)=touches.iter().find(|t|t.start_position().distance(center)<88.*scale.0){point=Some(t.position());}
 let mut d=point.map(|p|((p-center)/(58.*scale.0)).clamp_length_max(1.)).unwrap_or(Vec2::ZERO);d+=Vec2::new(keys.pressed(KeyCode::KeyD)as i32 as f32-keys.pressed(KeyCode::KeyA)as i32 as f32,keys.pressed(KeyCode::KeyS)as i32 as f32-keys.pressed(KeyCode::KeyW)as i32 as f32);d=d.clamp_length_max(1.);
 for mut n in &mut thumb{n.left=Val::Px(54.+d.x*48.);n.top=Val::Px(54.+d.y*48.);}g.input.drive=V::new(d.x,d.y);
 let held=|a|buttons.iter().any(|(b,p)|*b==a&&p);let now=[keys.pressed(KeyCode::KeyQ)||held(ButtonAction::Boost),keys.pressed(KeyCode::Space)||held(ButtonAction::Ram),keys.pressed(KeyCode::KeyE)||held(ButtonAction::Shield),keys.pressed(KeyCode::KeyR)||held(ButtonAction::Tow),keys.pressed(KeyCode::KeyF)||held(ButtonAction::HostileTow),keys.pressed(KeyCode::KeyC)||held(ButtonAction::Repair),keys.pressed(KeyCode::KeyV)||held(ButtonAction::Nitro)];for i in 0..7{if now[i]&&!prev[i]{g.latched[i]=true;}}*prev=now;
 let choice=[KeyCode::Digit1,KeyCode::Digit2,KeyCode::Digit3].into_iter().enumerate().find(|(i,k)|keys.pressed(*k)||held(ButtonAction::Choice(*i))).map(|(i,_)|i);if choice.is_some()&&choice!=*prev_choice{g.choice=choice;}*prev_choice=choice;
 let selected=(1..10).find(|&i|held(ButtonAction::Select(i)));if selected.is_some()&&selected!=*previous_target{g.target=if g.target==selected{None}else{selected};}*previous_target=selected;if keys.just_pressed(KeyCode::Tab){g.target=Some(g.target.map(|i|i%9+1).unwrap_or(1));}if keys.just_pressed(KeyCode::Backspace){g.target=None;}let extra=[keys.pressed(KeyCode::KeyZ)||held(ButtonAction::Extra(0)),keys.pressed(KeyCode::KeyX)||held(ButtonAction::Extra(1)),keys.pressed(KeyCode::KeyB)||held(ButtonAction::Extra(2)),keys.pressed(KeyCode::KeyN)||held(ButtonAction::Extra(3)),keys.pressed(KeyCode::KeyG)||held(ButtonAction::Ping)];for i in 0..4{if extra[i]&&!previous_extra[i]{g.extra[i]=true;}}if extra[4]&&!previous_extra[4]{g.ping=true;}*previous_extra=extra;
 let reset=keys.pressed(KeyCode::F5)||held(ButtonAction::Restart);if reset&&!*restart&&g.sim.result.is_some(){if let Some(net)=net{net.rematch();}else{g.sim=Sim::new(g.sim.seed.wrapping_add(1),g.role);}g.latched=[false;7];g.choice=None;g.target=None;}*restart=reset;
}
fn step(mut g:ResMut<Match>,net:Option<Res<Network>>){if g.review{return;}let player=Drive{drive:g.input.drive,boost:g.latched[0],ram:g.latched[1],shield:g.latched[2],tow:g.latched[3],tow_enemy:g.latched[4],repair:g.latched[5],nitro:g.latched[6],choice:g.choice.take(),target:g.target,ping:g.ping,extra:g.extra};g.latched=[false;7];g.ping=false;g.extra=[false;4];if let Some(net)=net{if let Some(world)=net.exchange(player){g.sim=world;}return;}let mut inputs=std::array::from_fn(|i|g.sim.bot(i));if !g.bot{inputs[0]=player;}g.sim.step(inputs);}
fn refresh_bodies(mut cmd:Commands,g:Res<Match>,art:Res<crate::Art>,models:Res<crate::ice_cars::IceCars>,paint:Res<TeamPaint>,roots:Query<(Entity,&Racer,&Children)>,bodies:Query<&BodyRole>){for(root,index,children)in &roots{let car=&g.sim.cars[index.0];let existing=children.iter().find_map(|id|bodies.get(id).ok().map(|role|(id,role.0)));if existing.is_some_and(|(_,role)|role==car.role){continue;}if let Some((id,_))=existing{cmd.entity(id).despawn();}let body=models.spawn(&mut cmd,&art,car.role,paint.0[car.team].clone(),car.team==0,index.0==0);cmd.entity(body).insert(BodyRole(car.role));cmd.entity(root).add_child(body);}}
fn visuals(g:Res<Match>,mut cars:Query<(&Racer,&mut Transform),(Without<Orb>,Without<Shield>,Without<Trail>)>,mut orbs:Query<(&Orb,&mut Transform,&mut Visibility),(Without<Racer>,Without<Shield>,Without<Trail>)>,mut shields:Query<(&Shield,&mut Visibility,&mut Transform),(Without<Racer>,Without<Orb>,Without<Trail>)>,mut trails:Query<(&Trail,&mut Visibility,&mut Transform),(Without<Racer>,Without<Orb>,Without<Shield>)>){
 for(i,mut tr)in &mut cars{let c=&g.sim.cars[i.0];let slope=ice::gradient(c.p);let up=Vec3::new(-slope.x,1.,-slope.z).normalize();let dir=Vec3::new(c.heading.x,slope.dot(c.heading),c.heading.z).normalize_or_zero();*tr=Transform::from_translation(point(c.p,0.08)).looking_to(if dir.length_squared()>0.1{dir}else{Vec3::NEG_Z},up).with_scale(Vec3::splat(if i.0==0{1.22}else{1.08}));}
 for(o,mut tr,mut v)in &mut orbs{let orb=&g.sim.orbs[o.0];*v=if g.sim.tick>=orb.ready{Visibility::Visible}else{Visibility::Hidden};tr.rotation=Quat::from_euler(EulerRot::XYZ,0.45,g.sim.tick as f32*0.025,0.45);tr.translation=point(orb.p,0.9+(g.sim.tick as f32*0.06).sin()*0.15);}
 for(i,mut v,mut tr)in &mut shields{*v=if g.sim.cars[i.0].shield>0{Visibility::Inherited}else{Visibility::Hidden};*tr=Transform::from_xyz(0.,0.6,0.).with_scale(Vec3::new(1.6,0.2,2.2));}
 for(i,mut v,mut tr)in &mut trails{let c=&g.sim.cars[i.0];*v=if c.cd[0]>310&&c.v.len()>4.{Visibility::Inherited}else{Visibility::Hidden};*tr=Transform::from_xyz(0.,0.62,3.2).with_scale(Vec3::new(0.75,0.16,1.7));}
}
fn mirror_update(g:Res<Match>,mirror:Res<Mirror>,mut mats:ResMut<Assets<IceMaterial>>,mut last:Local<Option<(u64,u32)>>){
 let stamp=(g.sim.seed,g.sim.tick);if *last==Some(stamp){return;}*last=Some(stamp);if let Some(mut m)=mats.get_mut(&mirror.0){let mut data=ReflectionData::default();for(i,c)in g.sim.cars.iter().enumerate(){let s=if i==0{1.22}else{1.08};let grad=ice::gradient(c.p);let up=Vec3::new(-grad.x,1.,-grad.z).normalize();let f=Vec3::new(c.heading.x,grad.dot(c.heading),c.heading.z).normalize_or_zero();let pos=point(c.p,0.08)+up*(0.70*s);data.centers[i]=pos.extend(c.team as f32);data.axes[i]=f.extend(s);data.boosts[i]=Vec4::new(if c.cd[0]>310&&c.v.len()>4.{1.}else{0.},0.,0.,0.);}m.extension.reflection=data;}
}
fn exhaust_update(g:Res<Match>,mut q:Query<(&Exhaust,&mut Transform,&mut Visibility)>){for(e,mut t,mut v)in &mut q{let c=&g.sim.cars[e.0];let active=c.cd[0]>310&&c.v.len()>4.;*v=if active{Visibility::Inherited}else{Visibility::Hidden};let len=1.6+0.5*(g.sim.tick as f32*0.31+e.1).sin();*t=Transform::from_xyz(e.1,0.75,2.45+len*0.45).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)).with_scale(Vec3::new(0.32,len,0.32));}}
// Keep the live close view above the actual analytic surface, including intermediate sightline points.
fn camera_clearance(mut position:Vec3,focus:Vec3)->Vec3{
 for k in 0..20{let t=k as f32/20.;let p=position.lerp(focus,t);let ground=ice::height(V::new(p.x,p.z));let required=1.4-(p.y-ground);if required>0.{position.y+=required/(1.-t);}}
 position
}
fn camera_follow(g:Res<Match>,time:Res<Time>,mut q:Query<&mut Transform,With<IceCamera>>){
 let c=&g.sim.cars[0];let p=c.p;let y=ice::height(p);
 let (focus,desired)=if g.sim.result.is_some(){(Vec3::new(0.,8.,0.),Vec3::new(0.,48.,45.))}else{
 let target=V::new(p.x*0.65,p.z*0.60-5.);let center=Vec3::new(target.x,(8.0_f32.max(y*0.60+4.)).max(ice::height(target)+2.2),target.z);
 let cam=V::new(p.x*0.65,p.z*0.45+40.);(center,Vec3::new(cam.x,(36.+y*0.25).max(ice::height(cam)+10.),cam.z))};
 let desired=camera_clearance(desired,focus);let blend=1.-(-time.delta_secs()*7.).exp();
 for mut tr in &mut q{let pos=if g.review{desired}else{camera_clearance(tr.translation.lerp(desired,blend),focus)};*tr=Transform::from_translation(pos).looking_at(focus,Vec3::Y);}
}

fn plates(g:Res<Match>,cam:Query<(&Camera,&GlobalTransform),With<IceCamera>>,scale:Res<bevy::ui::UiScale>,windows:Query<&Window,With<PrimaryWindow>>,mut roots:Query<(&Plate,&mut Node,&mut Visibility),Without<PlateFill>>,mut fills:Query<(&PlateFill,&mut Node),Without<Plate>>,mut labels:Query<(&PlateLabel,&mut Text)>){
 let Ok((camera,transform))=cam.single()else{return;};let Ok(window)=windows.single()else{return;};let width=window.width()/scale.0;let height=window.height()/scale.0;
 let mut slots=[None;10];let mut used:Vec<Vec2>=Vec::new();let mut order:Vec<usize>=(0..10).collect();order.sort_by(|&a,&b|{let distance=|i:usize|if i==0{-1000.}else{(g.sim.cars[i].p-g.sim.cars[0].p).len()};distance(a).total_cmp(&distance(b))});
 for i in order{let c=&g.sim.cars[i];if g.sim.result.is_some(){continue;}if let Ok(p)=camera.world_to_viewport(transform,point(c.p,2.8)){let p=p/scale.0;if p.x<25.||p.x>width-25.||p.y<98.||p.y>height-110.{continue;}if (p.x<250.&&p.y<476.)||(p.x>width-220.&&p.y<252.)||(p.x<210.&&p.y>height-200.)||(p.x>width-260.&&p.y>height-285.){continue;}
 let mut candidates=[p,p+Vec2::new(0.,-22.),p+Vec2::new(0.,22.)].into_iter();let choice=candidates.find(|q|q.y>97.&&q.y<height-if g.sim.cars[0].choices.is_empty(){110.}else{202.}&&q.x>25.&&q.x<width-25.&&!(q.x<250.&&q.y<476.)&&!(q.x>width-220.&&q.y<252.)&&!(q.x<210.&&q.y>height-200.)&&!(q.x>width-260.&&q.y>height-285.)&&used.iter().all(|r|(q.x-r.x).abs()>48.||(q.y-r.y).abs()>21.));if let Some(q)=choice{slots[i]=Some(q);used.push(q);}}}
 for(i,mut n,mut v)in &mut roots{if let Some(p)=slots[i.0]{n.left=Val::Px(p.x-24.);n.top=Val::Px(p.y-4.);*v=Visibility::Visible;}else{*v=Visibility::Hidden;}}
 for(i,mut n)in &mut fills{n.width=Val::Px(45.*g.sim.cars[i.0].hp/100.);}
 for(i,mut t)in &mut labels{let c=&g.sim.cars[i.0];**t=if i.0==0{"YOU".into()}else{format!("{}{}{}",if c.team==0{"B"}else{"R"},i.0%5+1,if c.outside{" OUT"}else{""})};}
}
fn hud(g:Res<Match>,net:Option<Res<Network>>,assets:Res<AssetServer>,mut labels:Query<(&Hud,&mut Text),(Without<RowLabel>,Without<ChoiceText>)>,mut rows:Query<(&RowLabel,&mut Text),(Without<Hud>,Without<ChoiceText>)>,mut choices:Query<(&Choice,&mut Visibility,&mut Skin),Without<EndPanel>>,mut texts:Query<(&ChoiceText,&mut Text),(Without<Hud>,Without<RowLabel>)>,mut icons:Query<(&ChoiceIcon,&mut ImageNode)>,mut dots:Query<(&Dot,&mut Node),Without<StatusFill>>,mut bars:Query<(&StatusFill,&mut Node),Without<Dot>>,mut end:Query<&mut Visibility,(With<EndPanel>,Without<Choice>)>){
 let s=&g.sim;let c=&s.cars[0];let n=s.counts();let names=["BOOST","RAM","SHIELD","TOW"];
 for(l,mut t)in &mut labels{**t=match l{Hud::Score=>format!("BLUE {}/5    {:02}:{:02}    RED {}/5",n[0],s.tick/3600,s.tick/60%60,n[1]),Hud::Role=>format!("{}  | CAR LV {}  SKILL LV {}",c.role.name(),c.car_level(),c.skill_level()),Hud::Status=>format!("HP {:03.0}  SPEED {:03.0} km/h  NITRO {:03.0}/{:.0}\n{}  | ASSISTS {}  | RETURNS {}",c.hp,ice::surface_speed(c.p,c.v)*3.6,c.energy,c.capacity(),if c.outside{"OUT / RESCUE AVAILABLE"}else{"IN PIT"},c.assists,c.returns),Hud::Network=>net.as_ref().map(|n|n.status()).unwrap_or_else(||"LOCAL / AI MATCH".into()),Hud::Target=>g.target.map(|i|format!("LOCK {} {} / TAB",i,s.cars[i].role.name())).unwrap_or_else(||"AUTO TARGET / TAB".into()),Hud::Extra(i)=>if *i==4{if c.ping_until>s.tick{"HELP SENT".into()}else{"G HELP".into()}}else{format!("{} x{}",["Z GRIP","X CLEAN","B SHARE","N SMOKE"][*i],c.supplies[*i])},Hud::Gear=>format!("WEAPON {}  /  ARMOR {}",c.weapon.name(),c.armor.name()),Hud::Supply(i)=>match i{0=>if c.cd[3]>0{format!("F {:.1}s",c.cd[3]as f32/60.)}else{"F PULL".into()},1=>if c.item_cd>0{format!("C x{} {:.0}s",c.repair,c.item_cd as f32/60.)}else{format!("C KIT x{}",c.repair)},_=>if c.item_cd>0{format!("V x{} {:.0}s",c.nitro,c.item_cd as f32/60.)}else{format!("V NITRO x{}",c.nitro)}},Hud::Help=>{let help=(1..5).filter(|&i|s.needs_help(i)).count();format!("{} ALLIES NEED HELP\nR ALLY TOW / F ENEMY PULL",help)},Hud::Skill(i)=>if c.cd[*i]>0{format!("{} {:.1}s",names[*i],c.cd[*i]as f32/60.)}else{names[*i].into()},Hud::Result=>format!("{}\nBLUE {} / RED {}\nRESCUES {}",match s.result{Some(Outcome::Blue)=>"BLUE TEAM WINS",Some(Outcome::Red)=>"RED TEAM WINS",Some(Outcome::Draw)=>"DRAW",None=>""},n[0],n[1],s.rescues)};}
 for(i,mut t)in &mut rows{let r=&s.cars[i.0];**t=format!("{} {} {:3.0}% {}",if g.target==Some(i.0){">"}else if i.0==0{"YOU"}else{if i.0<5{"B"}else{"R"}},r.role.name(),r.hp,if r.outside{"OUT"}else if r.ping_until>s.tick||s.needs_help(i.0){"HELP"}else{"IN"});}
 for(i,mut n)in &mut dots{let p=s.cars[i.0].p;n.left=Val::Px(86.+p.x/LIMIT*72.);n.top=Val::Px(86.+p.z/LIMIT*72.);}
 for(i,mut v,mut skin)in &mut choices{let u=c.choices.get(i.0);*v=if u.is_some()&&s.result.is_none(){Visibility::Visible}else{Visibility::Hidden};if let Some(u)=u{let want=if u.index()<4{Skin::Cyan}else if u.index()<8{Skin::Violet}else{Skin::Gold};if *skin!=want{*skin=want;}}}
 for(i,mut t)in &mut texts{if let Some(u)=c.choices.get(i.0){**t=if u.index()<8{format!("[{}] {}\n{}\nRANK {} > {}",i.0+1,u.name(),u.detail(),c.ranks[u.index()],c.ranks[u.index()]+1)}else{format!("[{}] {}\n{}\nEQUIP",i.0+1,u.name(),u.detail())};}}
 for(i,mut im)in &mut icons{if let Some(u)=c.choices.get(i.0){let index=match u{Upgrade::Engine=>1,Upgrade::Grip=>12,Upgrade::Mass=>0,Upgrade::Battery=>4,Upgrade::Boost=>16,Upgrade::Ram=>6,Upgrade::Shield=>13,Upgrade::Tow=>2,Upgrade::Bumper=>6,Upgrade::Pulse=>16,Upgrade::Hook=>2,Upgrade::Composite=>0,Upgrade::Anchor=>0,Upgrade::Reactive=>13};let next=comic::icon(&assets,index);if im.rect!=next.rect{*im=next;}}}
 for (i,mut n) in &mut bars{let fraction=match i.0{0=>c.hp/100.,1=>ice::surface_speed(c.p,c.v)/30.,_=>c.energy/c.capacity()};n.width=Val::Px(164.*fraction.clamp(0.,1.));}
 for mut v in &mut end{*v=if s.result.is_some(){Visibility::Visible}else{Visibility::Hidden};}
}
fn capture_frame(mut cmd:Commands,mut g:ResMut<Match>,time:Res<Time<Real>>,cam:Query<(&Camera,&GlobalTransform),With<IceCamera>>){if !g.capture{return;}g.frames+=1;if g.review{if g.frames>=90&&time.elapsed_secs()>=8.&&g.captures==0{g.captures=1;if let Ok((camera,tr))=cam.single(){let vp=camera.logical_viewport_size().unwrap_or(Vec2::new(1280.,720.));let car=camera.world_to_viewport(tr,point(g.sim.cars[0].p,1.0)).ok().map(|p|p/vp).unwrap_or(Vec2::splat(-1.));let rim=camera.world_to_viewport(tr,Vec3::new(0.,H,-R)).ok().map(|p|p/vp).unwrap_or(Vec2::splat(-1.));info!("ICE_FRAMING player={:.3},{:.3} far_rim={:.3},{:.3}",car.x,car.y,rim.x,rim.y);}cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(std::env::var("DUCHE_ICE_PNG").unwrap_or_else(|_|"screenshots/ice-replay.png".into())));}return;}let thresholds=[45,100,180];if (g.captures as usize)<thresholds.len()&&g.frames>=thresholds[g.captures as usize]{g.captures+=1;let path=format!("screenshots/ice-{:02}.png",g.captures);cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(path));}}
