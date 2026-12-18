//! @explain @coupled @purpose 材質の中で形式バージョンをまたいで変わらない要素を読む工程。材質種別の番号と、0以上1以下の係数を読む。
//! 材質の版ごとの並びが共通して使うため、係数の範囲を確認する場所を形式バージョンの数だけ散らさない。
//! テクスチャ1件の並びは形式バージョンによって変わるため`要素の読み取り::texture`が持つ。

use super::super::bytes::読取位置;
use super::super::checkマテリアル係数;
use crate::asset::実行時形式::シーン内容の読み書きError;

/// @contract 金属粗さPBRを表す材質種別の番号。どの版でも同じ番号である。
pub(super) const 金属粗さPBRの種別番号: u32 = 1;

/// @explain @contract 地表の層の重ね合わせを表す材質種別の番号。版6から現れる。
/// 注意: 番号は焼いたファイルの中に残るため、既存の番号を付け替えてはならない。
pub(super) const 地表の層の重ね合わせの種別番号: u32 = 2;

pub(super) fn try_係数を読む(入力: &mut 読取位置<'_>) -> Result<f32, シーン内容の読み書きError> {
    let 値 = 入力.try_f32()?;
    checkマテリアル係数(値)?;
    Ok(値)
}
