use bevy::{prelude::*,pbr::{ExtendedMaterial,MaterialExtension},render::render_resource::AsBindGroup,shader::ShaderRef};
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct InkExtension { #[uniform(100)] pub steps:u32 }
impl MaterialExtension for InkExtension {
 fn fragment_shader()->ShaderRef{"shaders/ink.wesl".into()}
 fn deferred_fragment_shader()->ShaderRef{"shaders/ink.wesl".into()}
}
pub type InkMaterial=ExtendedMaterial<StandardMaterial,InkExtension>;
