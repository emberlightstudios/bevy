mod fog;
mod gpu_preprocess;
mod light;
pub(crate) mod mesh;
mod mesh_bindings;
mod mesh_view_bindings;
mod morph;
pub(crate) mod skin;

pub use fog::*;
pub use gpu_preprocess::*;
pub use light::*;
pub use mesh::*;
pub use mesh_bindings::MeshLayouts;
pub use mesh_view_bindings::*;
pub use morph::*;
pub use skin::{extract_skins, prepare_skins, skins_use_uniform_buffers, SkinUniforms, MAX_JOINTS};

pub const CORE_3D_SHADOW_MAP_FORMAT: wgpu_types::TextureFormat =
    wgpu_types::TextureFormat::Depth32Float;

/// Transmittance colour target stored alongside each shadow map layer.
pub const SHADOW_TRANSMISSION_MAP_FORMAT: wgpu_types::TextureFormat =
    wgpu_types::TextureFormat::Rgba8Unorm;

/// Multiplicative blend for accumulating transmittance into a white-cleared map:
/// `dst_new = dst * src`, order independent.
pub const SHADOW_TRANSMISSION_BLEND: wgpu_types::BlendState = wgpu_types::BlendState {
    color: wgpu_types::BlendComponent {
        src_factor: wgpu_types::BlendFactor::Zero,
        dst_factor: wgpu_types::BlendFactor::Src,
        operation: wgpu_types::BlendOperation::Add,
    },
    alpha: wgpu_types::BlendComponent {
        src_factor: wgpu_types::BlendFactor::Zero,
        dst_factor: wgpu_types::BlendFactor::SrcAlpha,
        operation: wgpu_types::BlendOperation::Add,
    },
};
