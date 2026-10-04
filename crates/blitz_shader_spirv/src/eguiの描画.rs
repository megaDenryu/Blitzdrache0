//! eguiが出す開発用UIの描画の頂点段と画素段のSPIR-V。
//! ファイル名は`build_support/ui_spirv_compile.rs`の出力名と一致させる。

/// UIの頂点段。
pub static UI頂点SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui_vertex.spv"));
/// UIの画素段。
pub static UI画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ui_fragment.spv"));
