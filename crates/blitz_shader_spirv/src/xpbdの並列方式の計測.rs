//! XPBDの並列方式の計測に使うコンピュートのSPIR-V。
//! ファイル名は`build_support/xpbd_spirv_compile.rs`の出力名と一致させる。

/// 積分のコンピュート。
pub static 積分SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xpbd_integrate.spv"));
/// 乗数零化のコンピュート。
pub static 乗数零化SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xpbd_lambda_clear.spv"));
/// 原子加算の方式の拘束のコンピュート。
pub static 原子加算の拘束SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xpbd_atomic_constraint.spv"));
/// 原子加算の方式の適用のコンピュート。
pub static 原子加算の適用SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xpbd_atomic_apply.spv"));
/// 彩色の方式の拘束のコンピュート。
pub static 彩色の拘束SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xpbd_coloring_constraint.spv"));
/// 二段階の方式の拘束のコンピュート。
pub static 二段階の拘束SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xpbd_two_stage_constraint.spv"));
/// 二段階の方式の集約のコンピュート。
pub static 二段階の集約SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xpbd_two_stage_gather.spv"));
