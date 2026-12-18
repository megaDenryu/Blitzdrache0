//! @explain @coupled @contract @see テクスチャ1件を読む工程。受け取るのは読取位置、返すのは有無に応じた格納済みテクスチャである。
//! 版4までの並びと版5の並びの両方をここが持つ。どちらの並びで読むかは版ごとの組み立てが関数を選んで決める。
//! 版4までの並びは幅と高さと宣言長とRGBA8の画素列だけを持つため、読んだ値は格納形式RGBA8で縮小段を1本だけ持つ値へ写る。
//! これが版4から版5への昇格の変換にあたる。版4までのテクスチャは非圧縮の原寸1枚だけであり、この変換が正しい値になる。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版5」

use super::super::bytes::読取位置;
use super::super::テクスチャ格納形式のタグ::try_判別値から格納形式を読む;
use crate::asset::テクスチャの格納::{テクスチャ格納形式, 格納済みテクスチャ, 格納済みテクスチャの生成Error, 縮小段の寸法};
use crate::asset::実行時形式::{シーン内容の読み書きError, バイト列の読み書きError};

/// @explain 縮小段1本ぶんの最小バイト数。宣言長のu64と、最も小さい段であるRGBA8の1x1の4バイトの合計である。
const 縮小段最小長: usize = 12;

/// @explain テクスチャ1件を読む工程の署名。版ごとの組み立てが、その形式バージョンの並びを読む工程をこの形で受け取る。
pub(in crate::asset::実行時形式) type テクスチャを読む工程 = fn(&mut 読取位置<'_>) -> Result<Option<格納済みテクスチャ>, シーン内容の読み書きError>;

pub(in crate::asset::実行時形式::scene) fn try_版4までのテクスチャを読む(入力: &mut 読取位置<'_>) -> Result<Option<格納済みテクスチャ>, シーン内容の読み書きError> {
    let Some((幅, 高さ)) = try_有無と寸法を読む(入力)? else {
        return Ok(None);
    };
    let 宣言長 = 入力.try_u64()?;
    let 期待長 = 縮小段の寸法::try_new(幅, 高さ)
        .and_then(|寸法| テクスチャ格納形式::RGBA8.try_calc縮小段の格納バイト数(寸法))
        .map_err(格納済みテクスチャの生成Error::from)?;
    if 期待長 != 宣言長 {
        return Err(格納済みテクスチャの生成Error::宣言長と実長が一致しない { 期待長, 実長: 宣言長 }.into());
    }
    let 画素列 = try_段のバイト列を読む(入力, 宣言長)?;
    Ok(Some(格納済みテクスチャ::try_new(幅, 高さ, テクスチャ格納形式::RGBA8, vec![画素列])?))
}

pub(in crate::asset::実行時形式) fn try_版5のテクスチャを読む(入力: &mut 読取位置<'_>) -> Result<Option<格納済みテクスチャ>, シーン内容の読み書きError> {
    let Some((幅, 高さ)) = try_有無と寸法を読む(入力)? else {
        return Ok(None);
    };
    let 格納形式 = try_判別値から格納形式を読む(入力.try_u8()?)?;
    let 縮小段数 = 入力.try_件数(縮小段最小長)?;
    let mut 段ごとのバイト列 = Vec::with_capacity(縮小段数);
    for _ in 0..縮小段数 {
        let 宣言長 = 入力.try_u64()?;
        段ごとのバイト列.push(try_段のバイト列を読む(入力, 宣言長)?);
    }
    Ok(Some(格納済みテクスチャ::try_new(幅, 高さ, 格納形式, 段ごとのバイト列)?))
}

/// @explain @contract 有無の判別値と、有るときの幅と高さを読む。寸法が零のテクスチャはどの形式バージョンでも存在しない。
fn try_有無と寸法を読む(入力: &mut 読取位置<'_>) -> Result<Option<(u32, u32)>, シーン内容の読み書きError> {
    match 入力.try_u8()? {
        0 => Ok(None),
        1 => {
            let 幅 = 入力.try_u32()?;
            let 高さ = 入力.try_u32()?;
            if 幅 == 0 || 高さ == 0 {
                return Err(格納済みテクスチャの生成Error::寸法が0である.into());
            }
            Ok(Some((幅, 高さ)))
        }
        不正 => Err(バイト列の読み書きError::不正な有無判別値(不正).into()),
    }
}

fn try_段のバイト列を読む(入力: &mut 読取位置<'_>, 宣言長: u64) -> Result<Vec<u8>, シーン内容の読み書きError> {
    let 長さ = usize::try_from(宣言長).map_err(|_| バイト列の読み書きError::長さ表現不能)?;
    Ok(入力.try_バイト列(長さ)?.to_vec())
}
