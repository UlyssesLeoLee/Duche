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
pub(super) fn decorate(cmd:&mut Commands,a:&Art,ms:&mut Assets<StandardMaterial>,meshes:&mut Assets<Mesh>){
 let concrete=mat(ms,Color::srgb(0.50,0.46,0.43));let curb=mat(ms,Color::srgb(0.76,0.70,0.59));let grass=mat(ms,Color::srgb(0.20,0.31,0.17));let leaf=mat(ms,Color::srgb(0.43,0.56,0.19));let leaf_dark=mat(ms,Color::srgb(0.19,0.34,0.14));let bark=mat(ms,Color::srgb(0.29,0.20,0.13));let asphalt_patch=mat(ms,Color::srgb(0.125,0.15,0.20));let cone=mat(ms,Color::srgb(0.92,0.27,0.04));let building=mat(ms,Color::srgb(0.27,0.34,0.39));
 let ground=mat(ms,Color::srgb(0.30,0.36,0.34));let roof=mat(ms,Color::srgb(0.54,0.48,0.39));let wall=mat(ms,Color::srgb(0.44,0.44,0.39));let awning=mat(ms,Color::srgb(0.64,0.24,0.18));let trunk=meshes.add(Cylinder::new(0.18,2.4));let cone_mesh=meshes.add(Cone::new(0.30,0.8));
 for side in [-1.,1.]{
 block(cmd,a,Vec3::new(side*22.,-0.36,-105.),Vec3::new(24.,0.50,270.),ground.clone());
 block(cmd,a,Vec3::new(side*10.0,-0.10,-105.),Vec3::new(2.0,0.32,270.),concrete.clone());block(cmd,a,Vec3::new(side*11.4,-0.18,-105.),Vec3::new(1.2,0.20,270.),grass.clone());
 for i in 0..22{let z=20.-i as f32*9.5;let root=cmd.spawn((Transform::from_xyz(side*10.9,0.,z),RoadStrip(z))).id();
 for (x,y,d,w,h,l,m) in [(0.,0.17,0.,1.8,0.18,9.4,curb.clone()),(0.,0.29,-3.,0.05,0.04,0.1,a.ink.clone())]{let e=block(cmd,a,Vec3::new(x,y,d),Vec3::new(w,h,l),m);cmd.entity(root).add_child(e);}
 if i%2==0{let e=shape(cmd,a,trunk.clone(),Vec3::new(1.1*side,1.2,0.),Vec3::ONE,bark.clone());cmd.entity(root).add_child(e);for k in 0..5{let ang=k as f32*2.399;let p=Vec3::new(1.1*side+ang.cos()*0.75,2.5+(k%3)as f32*0.35,ang.sin()*0.8);let e=shape(cmd,a,a.sphere.clone(),p,Vec3::splat(2.2),if k%2==0{leaf.clone()}else{leaf_dark.clone()});cmd.entity(root).add_child(e);}}
 else{let e=block(cmd,a,Vec3::new(side*3.6,2.4,0.),Vec3::new(3.6,4.8,6.8),building.clone());cmd.entity(root).add_child(e);for k in 0..3{let e=block(cmd,a,Vec3::new(side*1.75,0.9+k as f32*1.2,0.),Vec3::new(0.09,0.55,4.4),a.glass.clone());cmd.entity(root).add_child(e);}}
 for k in 0..2{let x=side*(6.5+k as f32*5.0);let height=3.2+((i*3+k)%5)as f32*0.7;let e=block(cmd,a,Vec3::new(x,height*0.5,0.),Vec3::new(4.6,height,7.3),wall.clone());cmd.entity(root).add_child(e);let e=block(cmd,a,Vec3::new(x,height+0.12,0.),Vec3::new(4.8,0.28,7.5),roof.clone());cmd.entity(root).add_child(e);for z in [-2.3,0.,2.3]{let e=block(cmd,a,Vec3::new(x-side*2.33,height*0.62,z),Vec3::new(0.1,0.8,1.4),a.glass.clone());cmd.entity(root).add_child(e);}let e=block(cmd,a,Vec3::new(x-side*2.65,1.25,0.),Vec3::new(0.76,0.14,3.6),awning.clone());cmd.entity(root).add_child(e);}
 if i%3==0{for k in 0..3{let e=shape(cmd,a,cone_mesh.clone(),Vec3::new(-side*2.2,0.45,k as f32*1.15),Vec3::ONE,cone.clone());cmd.entity(root).add_child(e);let e=block(cmd,a,Vec3::new(-side*2.2,0.55,k as f32*1.15),Vec3::new(0.38,0.10,0.38),curb.clone());cmd.entity(root).add_child(e);}}
 }
 }
 for i in 0..42{let z=18.-i as f32*5.;let x=(((i*17)%47) as f32/47.-0.5)*14.;let e=block(cmd,a,Vec3::new(x,-0.067,z),Vec3::new(0.2+(i%4)as f32*0.17,0.012,1.2+(i%5)as f32*0.4),asphalt_patch.clone());cmd.entity(e).insert(RoadStrip(z));}
}
