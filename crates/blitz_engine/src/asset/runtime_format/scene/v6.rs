//! 版6のシーンと、最新版への変換。版6は材質1件が金属粗さPBRと地表の層の重ね合わせの2つの種別を表せるが、静的物理形状の節を持たない。
//! 描画対象の並びそのものは版7と同じであるため、共有の並びへ版6の要素の読み方を渡して読む。
//! 版6には節が無いため、読んだ結果は静的な衝突対象が0件のシーンになる。これが版6から版7への恒等の昇格である。
//! 版6で書き出す経路は検査だけが持つ。実行時形式の書き出しは常に最新版で行うためである。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版6」

#[cfg(test)]
mod conversion_tests;
#[cfg(test)]
mod roundtrip_tests;

use super::super::アセットの実行時形式の読み書きError;
use super::multi_material_body;
use super::read_element::版ごとの要素の読み方;
#[cfg(test)]
use super::write_element::版ごとの要素の書き方;
use crate::asset::scene_data::シーンデータ;

pub(super) fn try_シーン内容を読む(内容: &[u8]) -> Result<シーンデータ, アセットの実行時形式の読み書きError> {
    multi_material_body::try_マルチマテリアル本体を読む(内容, 版ごとの要素の読み方::版6())
}

#[cfg(test)]
pub(in crate::asset::runtime_format::scene) fn シーン内容を書く(シーン: &シーンデータ) -> Result<Vec<u8>, アセットの実行時形式の読み書きError> {
    multi_material_body::try_マルチマテリアル本体を書く(シーン, 版ごとの要素の書き方::版6())
}
