//! Dynamic analytic reflections for forward rendering, independent of game simulation.
use bevy::{prelude::*,pbr::{ExtendedMaterial,MaterialExtension},render::render_resource::{AsBindGroup,ShaderType},shader::ShaderRef};
#[derive(Clone,Copy,Debug,ShaderType)]pub struct ReflectionData{pub centers:[Vec4;10],pub axes:[Vec4;10],pub boosts:[Vec4;10]}
impl Default for ReflectionData{fn default()->Self{Self{centers:[Vec4::ZERO;10],axes:[Vec4::ZERO;10],boosts:[Vec4::ZERO;10]}}}
#[derive(Asset,AsBindGroup,TypePath,Debug,Clone,Default)]pub struct IceExtension{#[uniform(100)]pub reflection:ReflectionData}
impl MaterialExtension for IceExtension{fn fragment_shader()->ShaderRef{"shaders/ice_mirror.wesl".into()}}
pub type IceMaterial=ExtendedMaterial<StandardMaterial,IceExtension>;
