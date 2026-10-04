//! 光のにじみの縮小側と拡大側のSPIR-V。
//! ファイル名は`build_support/bloom_spirv_compile.rs`の出力名と一致させる。

use crate::{画素段のSPIRV, 頂点段のSPIRV};

/// 縮小側の前処理と縮小が共有する頂点段。
pub static 光のにじみ縮小側頂点SPIRV: 頂点段のSPIRV = 頂点段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/bloom_down_vertex.spv")));
/// 縮小側の前処理の画素段。
pub static 光のにじみ前処理SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/bloom_prefilter.spv")));
/// 縮小の画素段。
pub static 光のにじみ縮小SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/bloom_downsample.spv")));
/// 拡大側の頂点段。
pub static 光のにじみ拡大側頂点SPIRV: 頂点段のSPIRV = 頂点段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/bloom_up_vertex.spv")));
/// 拡大の画素段。
pub static 光のにじみ拡大SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/bloom_upsample.spv")));
