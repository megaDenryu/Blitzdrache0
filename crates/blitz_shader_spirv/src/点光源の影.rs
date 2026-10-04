//! 点光源の影を描く頂点段と画素段のSPIR-V。
//! ファイル名は`build_support/point_light_shadow_spirv_compile.rs`の出力名と一致させる。

use crate::{画素段のSPIRV, 頂点段のSPIRV};

/// 点光源の影の頂点段。
pub static 点光源の影の頂点SPIRV: 頂点段のSPIRV = 頂点段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/point_light_shadow_vertex.spv")));
/// 点光源の影の画素段。
pub static 点光源の影の画素段SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/point_light_shadow_fragment.spv")));
