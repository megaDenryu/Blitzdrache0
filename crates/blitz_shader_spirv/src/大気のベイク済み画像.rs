//! 大気のベイク済み画像を焼く4本のコンピュートのSPIR-V。
//! ファイル名は`build_support/atmosphere_spirv_compile.rs`の出力名と一致させる。

/// 透過率を焼くコンピュート。
pub static 大気透過率SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/atmosphere_transmittance.spv"));
/// 多重散乱を焼くコンピュート。
pub static 大気多重散乱SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/atmosphere_multiscatter.spv"));
/// スカイビューを焼くコンピュート。
pub static 大気スカイビューSPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/atmosphere_skyview.spv"));
/// 空中遠近を焼くコンピュート。
pub static 大気空中遠近SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/atmosphere_aerial.spv"));
