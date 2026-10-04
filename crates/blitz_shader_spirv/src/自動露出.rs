//! 自動露出の2本のコンピュートのSPIR-V。
//! ファイル名は`build_support/auto_exposure_spirv_compile.rs`の出力名と一致させる。

use crate::コンピュートシェーダーのSPIRV;

/// 明るさの分布を集計するコンピュート。
pub static 集計SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/auto_exposure_histogram.spv")));
/// 集計から露出を導出して適応させるコンピュート。
pub static 導出と適応SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/auto_exposure_resolve.spv")));
