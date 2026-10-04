//! スキニングのコンピュートのSPIR-V。
//! ファイル名は`build_support/skinning_spirv_compile.rs`の出力名と一致させる。

use crate::コンピュートシェーダーのSPIRV;

/// スキニングのコンピュート。
pub static スキニングSPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/skinning_compute.spv")));
