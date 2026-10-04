//! 粒子の族(粒子トイ・表面流・SPH)のコンピュート・頂点段・画素段のSPIR-V。
//! ファイル名は`build_support/particle_spirv_compile.rs`・`build_support/surface_flow_spirv_compile.rs`・`build_support/sph_spirv_compile.rs`の出力名と一致させる。

/// 粒子トイのコンピュート。
pub static 粒子コンピュートSPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/particle_compute.spv"));
/// 粒子トイの頂点段。
pub static 粒子頂点SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/particle_vertex.spv"));
/// 粒子トイの画素段。
pub static 粒子画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/particle_fragment.spv"));
/// 表面流のコンピュート。
pub static 表面流コンピュートSPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/surface_flow_compute.spv"));
/// 表面流の頂点段。
pub static 表面流頂点SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/surface_flow_vertex.spv"));
/// 表面流の画素段。
pub static 表面流画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/surface_flow_fragment.spv"));
/// SPHのコンピュート。
pub static SPHコンピュートSPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sph_compute.spv"));
/// SPHの頂点段。
pub static SPH頂点SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sph_vertex.spv"));
/// SPHの画素段。
pub static SPH画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sph_fragment.spv"));
