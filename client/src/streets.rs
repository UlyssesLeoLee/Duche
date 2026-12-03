//! Procedural 3D roadside and faceted vehicle meshes. No flat background replacement.
use bevy::{prelude::*,mesh::Indices,asset::RenderAssetUsages,render::render_resource::PrimitiveTopology};
use crate::{Art,block,shape,mat,RoadStrip};
pub(super) fn beveled(top_x:f32,top_z:f32)->Mesh{
 let mut pos=Vec::new();let mut normals=Vec::new();let mut uv=Vec::new();let mut indices=Vec::new();
 let bottom=[[-0.5,-0.5,-0.5],[0.5,-0.5,-0.5],[0.5,-0.5,0.5],[-0.5,-0.5,0.5]];
 let top=[[-top_x*0.5,0.5,-top_z*0.5],[top_x*0.5,0.5,-top_z*0.5],[top_x*0.5,0.5,top_z*0.5],[-top_x*0.5,0.5,top_z*0.5]];
 let faces=[[bottom[0],bottom[1],bottom[2],bottom[3]],[top[3],top[2],top[1],top[0]],[bottom[1],bottom[0],top[0],top[1]],[bottom[2],bottom[1],top[1],top[2]],[bottom[3],bottom[2],top[2],top[3]],[bottom[0],bottom[3],top[3],top[0]]];
 for face in faces{let n=(Vec3::from_array(face[1])-Vec3::from_array(face[0])).cross(Vec3::from_array(face[2])-Vec3::from_array(face[0])).normalize();let i=pos.len() as u32;pos.extend(face);normals.extend([n.to_array();4]);uv.extend([[0.,0.],[1.,0.],[1.,1.],[0.,1.]]);indices.extend([i,i+1,i+2,i,i+2,i+3]);}
 Mesh::new(PrimitiveTopology::TriangleList,RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION,pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL,normals).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0,uv).with_inserted_indices(Indices::U32(indices))
}

// Longitudinal car hull with chamfered shoulders, hood and bumper taper.
pub(super) fn shell(variant:usize,glass:bool)->Mesh{
 let mut pos=Vec::new();let mut normals=Vec::new();let mut uv=Vec::new();let mut ix=Vec::new();
 let mut rings:Vec<[Vec3;8]>=Vec::new();
 let sections:Vec<(f32,f32,f32,f32)>=if glass{
 // z, half width, bottom y, roof y. Different sedan/coupe/van silhouettes.
 let high=if variant==4{0.50}else if variant==2{0.44}else{0.40};
 vec![(-0.50,0.43,-0.48,-0.40),(-0.26,0.47,-0.48,high),(0.24,0.48,-0.48,high),(0.50,0.43,-0.48,-0.32)]
 }else{
 vec![(-0.50,0.34,-0.30,0.12),(-0.43,0.46,-0.46,0.33),(-0.27,0.50,-0.50,0.48),(0.19,0.50,-0.50,0.50),(0.41,0.46,-0.44,0.35),(0.50,0.36,-0.29,0.20)]
 };
 for (z,x,low,high) in sections{let d=(high-low).max(0.02);rings.push([Vec3::new(-x*0.76,low,z),Vec3::new(x*0.76,low,z),Vec3::new(x,low+d*0.28,z),Vec3::new(x,high-d*0.20,z),Vec3::new(x*0.78,high,z),Vec3::new(-x*0.78,high,z),Vec3::new(-x,high-d*0.20,z),Vec3::new(-x,low+d*0.28,z)]);}
 let mut face=|v: &[Vec3]|{let n=(v[1]-v[0]).cross(v[2]-v[0]).normalize_or_zero();if n.length_squared()<0.1{return;}let i=pos.len() as u32;for (j,p) in v.iter().enumerate(){pos.push(p.to_array());normals.push(n.to_array());uv.push([(j%2)as f32,(j/2)as f32]);}for k in 1..v.len()-1{ix.extend([i,i+k as u32,i+k as u32+1]);}};
 for w in rings.windows(2){for j in 0..8{let k=(j+1)%8;face(&[w[0][j],w[0][k],w[1][k],w[1][j]]);}}
 let mut front=rings[0];front.reverse();face(&front);face(rings.last().unwrap());drop(face);
 Mesh::new(PrimitiveTopology::TriangleList,RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION,pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL,normals).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0,uv).with_inserted_indices(Indices::U32(ix))
}

pub(super) fn decorate(cmd:&mut Commands,a:&Art,ms:&mut Assets<StandardMaterial>,meshes:&mut Assets<Mesh>){
 let concrete=mat(ms,Color::srgb(0.30,0.32,0.35));let curb=mat(ms,Color::srgb(0.54,0.49,0.43));let grass=mat(ms,Color::srgb(0.12,0.22,0.16));let leaf=mat(ms,Color::srgb(0.36,0.45,0.16));let leaf_dark=mat(ms,Color::srgb(0.13,0.29,0.20));let leaf_light=mat(ms,Color::srgb(0.56,0.57,0.22));let bark=mat(ms,Color::srgb(0.21,0.16,0.12));let crack=mat(ms,Color::srgb(0.055,0.064,0.08));let patch=mat(ms,Color::srgb(0.15,0.15,0.18));let cone=mat(ms,Color::srgb(0.77,0.19,0.06));let steel=mat(ms,Color::srgb(0.24,0.30,0.36));let wall=mat(ms,Color::srgb(0.23,0.25,0.29));let roof=mat(ms,Color::srgb(0.35,0.34,0.33));let awning=mat(ms,Color::srgb(0.53,0.16,0.10));
 let trunk=meshes.add(Cylinder::new(0.13,2.7));let cone_mesh=meshes.add(Cone::new(0.31,0.77));let foliage=meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap());
 for side in [-1.,1.]{
 block(cmd,a,Vec3::new(side*20.,-0.27,-105.),Vec3::new(22.,0.38,270.),grass.clone());
 block(cmd,a,Vec3::new(side*10.2,-0.13,-105.),Vec3::new(2.6,0.26,270.),concrete.clone());
 for i in 0..22{let z=20.-i as f32*9.5;let root=cmd.spawn((Transform::from_xyz(side*10.5,0.,z),RoadStrip(z),crate::zones::CityStrip)).id();
 let mut detail=|p:Vec3,s:Vec3,m:Handle<StandardMaterial>|{let e=block(cmd,a,p,s,m);cmd.entity(root).add_child(e);};
 // pavement joints, segmented concrete rail with alternating hazard blocks
 for k in 0..6{let z=-4.+k as f32*1.55;detail(Vec3::new(-side*0.8,0.017,z),Vec3::new(2.35,0.025,0.025),crack.clone());}
 detail(Vec3::new(-side*1.4,0.18,0.),Vec3::new(0.35,0.33,9.2),curb.clone());
 detail(Vec3::new(side*1.2,0.68,0.),Vec3::new(0.33,1.26,9.2),wall.clone());
 detail(Vec3::new(side*1.2,1.34,0.),Vec3::new(0.48,0.14,9.3),steel.clone());
 for z in [-3.6,0.,3.6]{detail(Vec3::new(side*1.2,0.75,z),Vec3::new(0.56,1.5,0.32),steel.clone());}
 if i%4==0{for k in 0..4{detail(Vec3::new(-side*1.85,0.34,-1.5+k as f32*0.7),Vec3::new(0.54,0.64,0.68),if k%2==0{cone.clone()}else{curb.clone()});}}
 if i%3==1{detail(Vec3::new(side*0.3,1.8,2.8),Vec3::new(0.12,3.6,0.12),steel.clone());detail(Vec3::new(-side*0.22,3.58,2.8),Vec3::new(1.1,0.13,0.28),steel.clone());detail(Vec3::new(-side*0.72,3.47,2.8),Vec3::new(0.25,0.12,0.27),a.white.clone());}
 if i%3==2{let x=side*7.;let height=2.6+((i*3)%4)as f32*0.62;detail(Vec3::new(x,height*0.5,0.),Vec3::new(5.2,height,7.3),wall.clone());detail(Vec3::new(x,height+0.10,0.),Vec3::new(5.4,0.25,7.5),roof.clone());for z in [-2.4,0.,2.4]{detail(Vec3::new(x-side*2.62,height*0.61,z),Vec3::new(0.09,0.72,1.4),a.glass.clone());detail(Vec3::new(x+side*0.6,height+0.38,z),Vec3::new(0.72,0.48,0.92),steel.clone());}detail(Vec3::new(x-side*2.95,1.2,0.),Vec3::new(0.85,0.12,4.),awning.clone());}
 drop(detail);
 // Jagged multi-size tree canopy, shrubs and cones.
 if i%3!=2{for (j,z) in [-2.6,2.4].into_iter().enumerate(){let x=side*(3.2+j as f32*1.7);let e=shape(cmd,a,trunk.clone(),Vec3::new(x,1.35,z),Vec3::ONE,bark.clone());cmd.entity(root).add_child(e);
 for k in 0..9{let ang=k as f32*2.39996;let r=0.55+(k%3)as f32*0.39;let p=Vec3::new(x+ang.cos()*r,2.38+(k%4)as f32*0.28,z+ang.sin()*r);let e=shape(cmd,a,foliage.clone(),p,Vec3::new(1.35+(k%3)as f32*0.44,1.1+(k%4)as f32*0.29,1.47+(k%2)as f32*0.48),[leaf_dark.clone(),leaf.clone(),leaf_light.clone()][k%3].clone());cmd.entity(root).add_child(e);}}}
 if i%4==0{for k in 0..3{let p=Vec3::new(-side*2.1,0.42,1.7+k as f32*0.9);let e=shape(cmd,a,cone_mesh.clone(),p,Vec3::ONE,cone.clone());cmd.entity(root).add_child(e);let e=block(cmd,a,p+Vec3::Y*0.02,Vec3::new(0.36,0.10,0.36),curb.clone());cmd.entity(root).add_child(e);}}
 }
 }
 for i in 0..68{let z=20.-i as f32*3.1;let x=(((i*17)%47) as f32/47.-0.5)*15.;let root=cmd.spawn((Transform::from_xyz(x,0.,z),RoadStrip(z))).id();let e=block(cmd,a,Vec3::new(0.,-0.055,0.),Vec3::new(0.36+(i%4)as f32*0.20,0.015,0.65+(i%5)as f32*0.29),patch.clone());cmd.entity(root).add_child(e);for k in 0..3{let q=Vec3::new(k as f32*0.19,-0.038,k as f32*0.23);let e=block(cmd,a,q,Vec3::new(0.025,0.012,0.44),crack.clone());cmd.entity(e).insert(Transform::from_translation(q).with_rotation(Quat::from_rotation_y((i%5)as f32*0.46+k as f32*0.7)).with_scale(Vec3::new(0.025,0.012,0.44)));cmd.entity(root).add_child(e);}}
}
