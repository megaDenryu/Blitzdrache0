//! ビルド時に埋め込まれた初期シェーダー(SPIR-V)。シーンシェーダーはホットリロードで
//! 置き換わるまでの起動直後の1回だけに使う。バイト列は`blitz_shader_spirv`の
//! 機能ごとのモジュールが持つ。
//! 明るさの圧縮シェーダーのホットリロードは粒子と同様に非対応(ビルド時コンパイルのみ)。埋め込んだSPIR-Vそのものへ掛ける検査(材質テクスチャ表への参照の非一様の装飾と、自動露出の単精度の四則の融合禁止の装飾)は`spirv_checks`が持つ。

#[path = "embedded_shaders/particle_shaders.rs"]
mod particle_shaders;
#[path = "embedded_shaders/scene_shaders.rs"]
mod scene_shaders;
#[cfg(test)]
#[path = "embedded_shaders/spirv_checks.rs"]
mod spirv_checks;

use blitz_render::{シェーダー束, 大気のベイク済み画像のシェーダー一式};
use blitz_shader_spirv::eguiの描画;
use blitz_shader_spirv::シャドウ;
use blitz_shader_spirv::スキニング;
use blitz_shader_spirv::光のにじみ;
use blitz_shader_spirv::大気のベイク済み画像;
use blitz_shader_spirv::明るさの圧縮;
use blitz_shader_spirv::点光源の影;

use super::super::{粒子のシェーダーの種類, 表示の据え付けエラー};

/// 大気のベイク済み画像のコンピュートシェーダーだけを組み立てる。読み戻し検査はレンダラーを作らないため、束の全部を要らない。
pub(crate) fn 埋め込み大気のベイク済み画像シェーダーを生成する() -> Result<大気のベイク済み画像のシェーダー一式, 表示の据え付けエラー> {
    Ok(大気のベイク済み画像のシェーダー一式 {
        透過率: super::埋め込みシェーダーの組み立て::コンピュートシェーダーを生成する(&大気のベイク済み画像::大気透過率SPIRV)?,
        多重散乱: super::埋め込みシェーダーの組み立て::コンピュートシェーダーを生成する(&大気のベイク済み画像::大気多重散乱SPIRV)?,
        スカイビュー: super::埋め込みシェーダーの組み立て::コンピュートシェーダーを生成する(&大気のベイク済み画像::大気スカイビューSPIRV)?,
        空中遠近: super::埋め込みシェーダーの組み立て::コンピュートシェーダーを生成する(&大気のベイク済み画像::大気空中遠近SPIRV)?,
    })
}

/// レンダラー生成に渡す全シェーダーを埋め込みSPIR-Vから組み立てる(判断38)。
/// 粒子系シェーダーは粒子のシェーダーの種類を指定したときだけ含める。空中遠近合成のシェーダーは合成しない世界でも含める
/// (合成の資源を作るかはレンダラーの生成条件が決める)。
pub(crate) fn 埋め込みシェーダー束を生成する(粒子: Option<粒子のシェーダーの種類>) -> Result<シェーダー束, 表示の据え付けエラー> {
    Ok(シェーダー束 {
        シーン: scene_shaders::組む()?,
        シャドウ: super::埋め込みシェーダーの組み立て::シェーダー一式を生成する(&シャドウ::シャドウ頂点SPIRV, &シャドウ::シャドウ画素段SPIRV)?,
        点光源の影: super::埋め込みシェーダーの組み立て::シェーダー一式を生成する(&点光源の影::点光源の影の頂点SPIRV, &点光源の影::点光源の影の画素段SPIRV)?,
        空: super::embedded_sky_shaders::埋め込み空シェーダーを生成する()?,
        大気のベイク済み画像: 埋め込み大気のベイク済み画像シェーダーを生成する()?,
        遠方環境: super::embedded_derived_environment_shaders::埋め込み遠方環境シェーダー一式を生成する()?,
        明るさの圧縮: super::埋め込みシェーダーの組み立て::シェーダー一式を生成する(&明るさの圧縮::明るさの圧縮頂点SPIRV, &明るさの圧縮::明るさの圧縮画素段SPIRV)?,
        自動露出: super::embedded_auto_exposure_shaders::埋め込み自動露出シェーダーを生成する()?,
        局所可視性: super::embedded_local_visibility_shaders::埋め込み局所可視性シェーダーを生成する()?,
        クラスタ選別: super::embedded_cluster_light_assignment_shader::埋め込みクラスタ選別シェーダーを生成する()?,
        時間再構成: super::embedded_temporal_reconstruction_shaders::埋め込み時間再構成シェーダーを生成する()?,
        光のにじみ前処理: super::埋め込みシェーダーの組み立て::シェーダー一式を生成する(&光のにじみ::光のにじみ縮小側頂点SPIRV, &光のにじみ::光のにじみ前処理SPIRV)?,
        光のにじみ縮小: super::埋め込みシェーダーの組み立て::シェーダー一式を生成する(&光のにじみ::光のにじみ縮小側頂点SPIRV, &光のにじみ::光のにじみ縮小SPIRV)?,
        光のにじみ拡大: super::埋め込みシェーダーの組み立て::シェーダー一式を生成する(&光のにじみ::光のにじみ拡大側頂点SPIRV, &光のにじみ::光のにじみ拡大SPIRV)?,
        ui: super::埋め込みシェーダーの組み立て::シェーダー一式を生成する(&eguiの描画::UI頂点SPIRV, &eguiの描画::UI画素段SPIRV)?,
        スキニング: super::埋め込みシェーダーの組み立て::コンピュートシェーダーを生成する(&スキニング::スキニングSPIRV)?,
        布: super::embedded_cloth_shaders::埋め込み布シェーダーを生成する()?,
        粒子: particle_shaders::表示モードから選ぶ(粒子)?,
    })
}
