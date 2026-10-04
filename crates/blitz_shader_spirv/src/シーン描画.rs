//! シーン描画の頂点段1本と、照明問い合わせ契約と材質変種の組ごとの画素段4本のSPIR-V。
//! ファイル名は`build_support/spirv_compile.rs`の出力名と一致させる。

/// 4組の画素段が共有するシーンの頂点段。
pub static 頂点SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/vertex.spv"));
/// 定数近似の契約の標準金属粗さPBRの画素段。
pub static 画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/fragment.spv"));
/// 遠方環境の契約の標準金属粗さPBRの画素段。
pub static 遠方環境の画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/scene_distant_environment_fragment.spv"));
/// 定数近似の契約の地表の層の重ね合わせの画素段。
pub static 地表の層の画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/scene_surface_layer_fragment.spv"));
/// 遠方環境の契約の地表の層の重ね合わせの画素段。
pub static 地表の層の遠方環境の画素段SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/scene_surface_layer_distant_environment_fragment.spv"));
