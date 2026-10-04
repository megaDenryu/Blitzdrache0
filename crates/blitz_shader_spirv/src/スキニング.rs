//! スキニングのコンピュートのSPIR-V。
//! ファイル名は`build_support/skinning_spirv_compile.rs`の出力名と一致させる。

/// スキニングのコンピュート。
pub static スキニングSPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/skinning_compute.spv"));
