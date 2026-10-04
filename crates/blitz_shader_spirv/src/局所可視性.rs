//! 局所可視性補正の2本のコンピュートのSPIR-V。
//! ファイル名は`build_support/local_visibility_spirv_compile.rs`の出力名と一致させる。

use crate::コンピュートシェーダーのSPIRV;

/// 遮蔽を標本化するコンピュート。
pub static 遮蔽の標本化SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/local_visibility_occlusion.spv")));
/// 両側ぼかしのコンピュート。
pub static 両側ぼかしSPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/local_visibility_blur.spv")));
