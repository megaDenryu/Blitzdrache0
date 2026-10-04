//! ビルド時に埋め込まれた初期シェーダー(SPIR-V)。シーンシェーダーはホットリロードで
//! 置き換わるまでの起動直後の1回だけに使う。バイト列は`blitz_shader_spirv`の
//! 機能ごとのモジュールが持つ。
//! 明るさの圧縮シェーダーのホットリロードは粒子と同様に非対応(ビルド時コンパイルのみ)。埋め込んだSPIR-Vそのものへ掛ける検査(材質テクスチャ表への参照の非一様の装飾と、自動露出の単精度の四則の融合禁止の装飾)は`spirv_checks`が持つ。

mod particle_shaders;
mod scene_shaders;
#[cfg(test)]
mod spirv_checks;

use blitz_render::{コンピュートシェーダー, シェーダー一式, シェーダー束, 大気のベイク済み画像のシェーダー一式};
use blitz_shader_spirv::eguiの描画::{UI画素段SPIRV, UI頂点SPIRV};
use blitz_shader_spirv::シャドウ::{シャドウ画素段SPIRV, シャドウ頂点SPIRV};
use blitz_shader_spirv::スキニング::スキニングSPIRV;
use blitz_shader_spirv::光のにじみ::{光のにじみ前処理SPIRV, 光のにじみ拡大SPIRV, 光のにじみ拡大側頂点SPIRV, 光のにじみ縮小SPIRV, 光のにじみ縮小側頂点SPIRV};
use blitz_shader_spirv::大気のベイク済み画像::{大気スカイビューSPIRV, 大気多重散乱SPIRV, 大気空中遠近SPIRV, 大気透過率SPIRV};
use blitz_shader_spirv::明るさの圧縮::{明るさの圧縮画素段SPIRV, 明るさの圧縮頂点SPIRV};
use blitz_shader_spirv::点光源の影::{点光源の影の画素段SPIRV, 点光源の影の頂点SPIRV};

use crate::cli::{空中遠近合成指定, 粒子表示モード};
use crate::error::起動エラー;

/// 大気のベイク済み画像のコンピュートシェーダーだけを組み立てる。読み戻し検査はレンダラーを作らないため、束の全部を要らない。
pub(crate) fn 埋め込み大気のベイク済み画像シェーダーを生成する() -> Result<大気のベイク済み画像のシェーダー一式, 起動エラー> {
    Ok(大気のベイク済み画像のシェーダー一式 {
        透過率: コンピュートシェーダー::生成する(大気透過率SPIRV.to_vec())?,
        多重散乱: コンピュートシェーダー::生成する(大気多重散乱SPIRV.to_vec())?,
        スカイビュー: コンピュートシェーダー::生成する(大気スカイビューSPIRV.to_vec())?,
        空中遠近: コンピュートシェーダー::生成する(大気空中遠近SPIRV.to_vec())?,
    })
}

/// レンダラー生成に渡す全シェーダーを埋め込みSPIR-Vから組み立てる(判断38)。
/// 粒子系シェーダーは粒子トイまたは表面流の指定時だけ含める。空パスは起動指定`--no-aerial-composite`の
/// 有無で空中遠近合成シェーダーの有無を選ぶ。
pub(crate) fn 埋め込みシェーダー束を生成する(表示: 粒子表示モード, 空中遠近合成: 空中遠近合成指定) -> Result<シェーダー束, 起動エラー> {
    Ok(シェーダー束 {
        シーン: scene_shaders::組む()?,
        シャドウ: シェーダー一式::生成する(シャドウ頂点SPIRV.to_vec(), シャドウ画素段SPIRV.to_vec())?,
        点光源の影: シェーダー一式::生成する(点光源の影の頂点SPIRV.to_vec(), 点光源の影の画素段SPIRV.to_vec())?,
        空: crate::embedded_sky_shaders::埋め込み空シェーダーを生成する(空中遠近合成)?,
        大気のベイク済み画像: 埋め込み大気のベイク済み画像シェーダーを生成する()?,
        遠方環境: crate::embedded_derived_environment_shaders::埋め込み遠方環境シェーダー一式を生成する()?,
        明るさの圧縮: シェーダー一式::生成する(明るさの圧縮頂点SPIRV.to_vec(), 明るさの圧縮画素段SPIRV.to_vec())?,
        自動露出: crate::embedded_auto_exposure_shaders::埋め込み自動露出シェーダーを生成する()?,
        局所可視性: crate::embedded_local_visibility_shaders::埋め込み局所可視性シェーダーを生成する()?,
        クラスタ選別: crate::embedded_cluster_light_assignment_shader::埋め込みクラスタ選別シェーダーを生成する()?,
        時間再構成: crate::embedded_temporal_reconstruction_shaders::埋め込み時間再構成シェーダーを生成する()?,
        光のにじみ前処理: シェーダー一式::生成する(光のにじみ縮小側頂点SPIRV.to_vec(), 光のにじみ前処理SPIRV.to_vec())?,
        光のにじみ縮小: シェーダー一式::生成する(光のにじみ縮小側頂点SPIRV.to_vec(), 光のにじみ縮小SPIRV.to_vec())?,
        光のにじみ拡大: シェーダー一式::生成する(光のにじみ拡大側頂点SPIRV.to_vec(), 光のにじみ拡大SPIRV.to_vec())?,
        ui: シェーダー一式::生成する(UI頂点SPIRV.to_vec(), UI画素段SPIRV.to_vec())?,
        スキニング: コンピュートシェーダー::生成する(スキニングSPIRV.to_vec())?,
        布: crate::embedded_cloth_shaders::埋め込み布シェーダーを生成する()?,
        粒子: particle_shaders::表示モードから選ぶ(表示)?,
    })
}
