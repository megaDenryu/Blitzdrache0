//! CLI起動設定からアプリの初期状態を構築する。見え方の方式の組の決定は`time_of_day::scene_policy`が、世界の描画の組み立て方の決定は`world_composition`が持ち、
//! 時間進行の構成値の組み立ては`time_advance_policy`が持つ。

mod time_advance_policy;
mod world_composition;

#[cfg(test)]
pub(in crate::app) use time_advance_policy::時間進行の構成値を組む;
pub(in crate::app) use world_composition::世界の描画構成;
#[cfg(test)]
pub(in crate::app) use world_composition::決める;

use super::scene_camera::シーン初期カメラを作る;
use super::{streaming, アプリ};
use crate::cli::起動設定;
use crate::error::起動エラー;
use crate::hot_reload::ホットリローダー;
use crate::input::{カメラ操作の適用の方式, 入力状態};
use blitz_render::クリアカラー;

impl アプリ {
    /// チャンク目録の読込と読込ワーカーの起動を伴い失敗しうるため、結果を返す。
    pub(crate) fn 生成する(起動設定: 起動設定, クリア色: クリアカラー) -> Result<Self, 起動エラー> {
        let 大域ずらし量 = 起動設定.平行移動.大域ずらし量;
        let シーン基準ライティング = super::scene_lighting::シーン初期ライティングを作る(
            &起動設定.シーン,
            起動設定.ライティング.有効,
            大域ずらし量,
            &起動設定.シャドウ計測,
            起動設定.ライティング.局所光の件数,
            起動設定.ライティング.影を落とす灯の件数,
        )?;
        let 見え方 = super::time_of_day::scene_policy::見え方の方式の組を決める(&起動設定)?;
        let mut 天空 = super::time_of_day::天空配線::生成する(super::time_of_day::生成材料 {
            空と照明と露出: 見え方.空と照明と露出(),
            時間帯: &起動設定.時間帯,
            起動モード: 起動設定.モード,
            基準ライティング: シーン基準ライティング,
            明示境界を使わないか: 起動設定.シャドウ計測.明示境界を使わない,
        })?;
        天空.段差走査を組む(起動設定.モード)?;
        let 世界の描画構成 = world_composition::決める(&見え方, 起動設定.局所可視性.可視度の固定);
        let ストリーミング = streaming::ストリーミング配線を構築する(&起動設定)?;
        let 自己操作 = super::self_operation_wiring::自己操作の配線::起動設定から作る(&起動設定);
        let 報告要求 = super::report_requests::報告要求::起動設定から作る(&起動設定);
        let 検収の観測 = super::verification_observation::検収の観測::起動設定から作る(&起動設定);
        // 読み戻し検収とフレームダンプ先は起動設定から動かす。これより後で起動設定を丸ごと借りる工程は無い。
        let 検収の起動設定 = super::verification_launch_settings::検収の起動設定::生成する(起動設定.読み戻し検収, 起動設定.フレームダンプ先, 報告要求);
        Ok(Self {
            据え付け: None,
            起動モード: 起動設定.モード,
            視点: super::view_wiring::視点の配線::生成する(シーン初期カメラを作る(起動設定.シーン.種別(), &起動設定.平行移動)),
            一度だけ使う設定: Some(super::one_time_launch_settings::起動時に一度だけ使う設定::生成する(
                起動設定.シーン,
                起動設定.アセットの置き場,
                見え方.フレームの組み立て().空中遠近合成(),
                起動設定.粒子表示,
                起動設定.開発ui初期有効,
                起動設定.布モード,
            )),
            大域ずらし量,
            描画対象の並べ方: 起動設定.描画対象の並べ方,
            入力状態: 入力状態::生成する(カメラ操作の適用の方式::起動モードから決める(起動設定.モード)),
            世界実行: crate::world_execution::世界実行::起動設定から作る(起動設定.遊ぶゲーム, 起動設定.モード),
            時間進行: super::time_step::時間進行配線::起動モードから作る(起動設定.モード, time_advance_policy::時間進行の構成値を組む()),
            クリア色,
            天空,
            世界の描画構成,
            検収の起動設定,
            検収の観測,
            計測つまみ: super::frame::描画の計測つまみ::起動設定から作る(起動設定.画素診断, 起動設定.影キャスター全体有効),
            露出: 起動設定.露出,
            ブレンド: 起動設定.ブレンド,
            布の配線: super::cloth_wiring::布の配線::布を持たない状態から始める(),
            アニメーション: None,
            アニメ時刻: blitz_math::秒::生成する(0.0),
            資源の配線: super::resource_wiring::資源の配線::生成する(ホットリローダー::生成する(&起動設定.シェーダーの入口ファイル), ストリーミング),
            描画束の台帳: super::draw_bundle_ledger::描画束の台帳::生成する(
                super::visibility::選別のつまみ {
                    可視判定有効: 起動設定.インスタンス可視判定有効,
                    段選択有効: 起動設定.インスタンス段選択有効,
                    影キャスター有効: 起動設定.インスタンス影キャスター有効,
                    キャスター距離分布を数える: 起動設定.キャスター距離分布報告,
                    影の視距離: 起動設定.シャドウ計測.影の視距離,
                },
                起動設定.遠景影キャスター有効,
            ),
            自己操作,
            起動時エラー: None,
        })
    }
}
