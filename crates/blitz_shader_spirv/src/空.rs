//! 空パスと空中遠近合成のSPIR-V。頂点段は2つの画素段が共有する。
//! ファイル名は`build_support/sky_spirv_compile.rs`の出力名と一致させる。

use crate::{画素段のSPIRV, 頂点段のSPIRV};

/// 空パスと空中遠近合成が共有する頂点段。
pub static 空頂点SPIRV: 頂点段のSPIRV = 頂点段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/sky_vertex.spv")));
/// 空パスの画素段。
pub static 空画素段SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/sky_atmosphere_fragment.spv")));
/// 空中遠近合成の画素段。
pub static 空中遠近合成画素段SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/aerial_composite_fragment.spv")));
