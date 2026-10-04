//! 布シミュレーションのコンピュートと、布の描画とシャドウのSPIR-V(判断54)。
//! ファイル名は`build_support/cloth_spirv_compile/compile_table.rs`の出力名と一致させる。

use crate::{コンピュートシェーダーのSPIRV, 画素段のSPIRV, 頂点段のSPIRV};

/// 介入のコンピュート。
pub static 介入SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_intervention.spv")));
/// 積分のコンピュート。
pub static 積分SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_integrate.spv")));
/// 目標の確定のコンピュート。
pub static 目標の確定SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_target_update.spv")));
/// 乗数零化のコンピュート。
pub static 乗数零化SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_lambda_clear.spv")));
/// 拘束のコンピュート。
pub static 拘束SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_constraint.spv")));
/// 目標拘束のコンピュート。
pub static 目標拘束SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_target_constraint.spv")));
/// 曲げ拘束のコンピュート。
pub static 曲げ拘束SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_bending_constraint.spv")));
/// ハッシュ消去のコンピュート。
pub static ハッシュ消去SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_hash_clear.spv")));
/// ハッシュ格納のコンピュート。
pub static ハッシュ格納SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_hash_store.spv")));
/// 分離のコンピュート。
pub static 分離SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_separate.spv")));
/// 床とカプセルの押し出しのコンピュート。
pub static 床とカプセルの押し出しSPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_collision_push_out.spv")));
/// 仕上げのコンピュート。
pub static 仕上げSPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_finish.spv")));
/// 描画用の頂点を生成するコンピュート。
pub static 頂点生成SPIRV: コンピュートシェーダーのSPIRV = コンピュートシェーダーのSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_vertex_gen.spv")));
/// 布の描画の頂点段。
pub static 描画頂点SPIRV: 頂点段のSPIRV = 頂点段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_draw_vertex.spv")));
/// 定数近似の契約の布の描画の画素段。
pub static 描画画素段SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_draw_fragment.spv")));
/// 遠方環境の契約の画素段。頂点段は定数近似の契約と同じものを組み合わせる。
pub static 遠方環境の描画画素段SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_draw_distant_environment_fragment.spv")));
/// 布のシャドウの頂点段。
pub static シャドウ頂点SPIRV: 頂点段のSPIRV = 頂点段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_shadow_vertex.spv")));
/// 布のシャドウの画素段。
pub static シャドウ画素段SPIRV: 画素段のSPIRV = 画素段のSPIRV::埋め込みバイト列から生成する(include_bytes!(concat!(env!("OUT_DIR"), "/cloth_shadow_fragment.spv")));
