//! 時間再構成の頂点段と画素段のSPIR-V。
//! ファイル名は`build_support/temporal_reconstruction_spirv_compile.rs`の出力名と一致させる。

/// 時間再構成の頂点段。
pub static 頂点SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/temporal_reconstruction_vertex.spv"));
/// 時間再構成の画素段。
pub static 画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/temporal_reconstruction_fragment.spv"));
