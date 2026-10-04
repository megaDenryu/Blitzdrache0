//! 遠方環境を生成するコンピュートのSPIR-V。
//! ファイル名は`build_support/atmosphere_spirv_compile.rs`の出力名と一致させる。

use crate::コンピュートシェーダーのSPIRV;

/// 遠方環境を生成するコンピュート。
pub static 遠方環境SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/distant_environment.spv")));
