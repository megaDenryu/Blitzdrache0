//! クラスタの選別のコンピュートのSPIR-V。
//! ファイル名は`build_support/cluster_light_assignment_spirv_compile.rs`の出力名と一致させる。

/// クラスタごとに光源を選別するコンピュート。
pub static 選別SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cluster_light_assignment.spv"));
