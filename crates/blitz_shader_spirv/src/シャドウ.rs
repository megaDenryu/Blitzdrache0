//! 平行光源のシャドウマップを描く頂点段と画素段のSPIR-V。
//! ファイル名は`build_support/shadow_spirv_compile.rs`の出力名と一致させる。

use crate::{画素段のSPIRV, 頂点段のSPIRV};

/// シャドウの頂点段。
pub static シャドウ頂点SPIRV: 頂点段のSPIRV = 頂点段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/shadow_vertex.spv")));
/// シャドウの画素段。
pub static シャドウ画素段SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/shadow_fragment.spv")));
