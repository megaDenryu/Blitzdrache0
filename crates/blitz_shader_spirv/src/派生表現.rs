//! 遠方環境から派生表現を作る3本のコンピュートのSPIR-V。
//! ファイル名は`build_support/derived_environment_spirv_compile.rs`の出力名と一致させる。

use crate::コンピュートシェーダーのSPIRV;

/// 拡散照度を作るコンピュート。
pub static 拡散照度SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/diffuse_irradiance.spv")));
/// 鏡面畳込みを作るコンピュート。
pub static 鏡面畳込みSPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/specular_prefilter.spv")));
/// 反射率積分表を作るコンピュート。
pub static 反射率積分表SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/brdf_integration.spv")));
