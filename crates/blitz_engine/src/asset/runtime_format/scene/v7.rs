//! 版7のシーン。描画対象・スキン・アニメーションの後ろに静的物理形状の節を持つ。
//! これが最新版であるため、読み取り結果は変換を挟まずそのまま`シーンデータ`である。
//! 描画対象の並びは版6と同じであり、共有の並びへ版7の要素の読み方と書き方を渡す。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版7」

#[cfg(test)]
mod roundtrip_tests;

use super::super::{try_実行時アセットを格納する, アセットの実行時形式の読み書きError, アセット形式版, 実行時アセットKind};
use super::multi_material_body;
use super::read_element::版ごとの要素の読み方;
use super::write_element::版ごとの要素の書き方;
use crate::asset::scene_data::シーンデータ;

pub(super) fn try_シーン内容を格納する(シーン: &シーンデータ) -> Result<Vec<u8>, アセットの実行時形式の読み書きError> {
    let 内容 = multi_material_body::try_マルチマテリアル本体を書く(シーン, 版ごとの要素の書き方::版7())?;
    try_実行時アセットを格納する(アセット形式版::V7, 実行時アセットKind::シーン, &内容)
}

pub(super) fn try_シーン内容を読む(内容: &[u8]) -> Result<シーンデータ, アセットの実行時形式の読み書きError> {
    multi_material_body::try_マルチマテリアル本体を読む(内容, 版ごとの要素の読み方::版7())
}
