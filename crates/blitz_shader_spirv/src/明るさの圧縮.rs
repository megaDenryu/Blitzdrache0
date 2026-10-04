//! 明るさの圧縮の頂点段と画素段のSPIR-V。
//! ファイル名は`build_support/tonemap_spirv_compile.rs`の出力名と一致させる。

/// 明るさの圧縮の頂点段。
pub static 明るさの圧縮頂点SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/tonemap_vertex.spv"));
/// 明るさの圧縮の画素段。
pub static 明るさの圧縮画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/tonemap_fragment.spv"));
