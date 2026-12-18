//! @explain @contract @see 1つの成分のチャンネルを、版8の並びから実行用のキーの列として読む。並びは、有無の1バイト・キーの数・キーごとの(時刻のフリック数・値・入りの接線・出の接線・次の区間の式の判別値)である。
//! キーの時刻の順と範囲は、アニメーションクリップを整数の時刻のキーから作る関数(`アニメーションクリップ::try_fromジョイントごとのキー`)が検査する。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版8」

use crate::asset::実行時形式::{アニメーションの読み書きError, シーン内容の読み書きError, バイト列の読み書きError};
use crate::asset::{クリップの中の時刻, チャンネルの値, 実行用のキー};
use blitz_timeline::タイムラインの時間差;

use super::super::super::bytes::読取位置;
use super::super::super::区間の式のタグ;
use super::成分の読み取り::try_成分を読む;

const 時刻長: usize = 8; // フリック数の64ビット整数
const 区間の式の判別値長: usize = 1;
const 単精度長: usize = 4;

pub(super) fn try_読む<値: チャンネルの値, const 成分数: usize>(
    入力: &mut 読取位置<'_>,
    値を作る: fn([f32; 成分数]) -> Result<値, シーン内容の読み書きError>,
    接線を作る: fn([f32; 成分数]) -> Result<値::接線, シーン内容の読み書きError>,
) -> Result<Option<Vec<実行用のキー<値>>>, シーン内容の読み書きError> {
    match 入力.try_u8()? {
        0 => Ok(None),
        1 => Ok(Some(try_キーlistを読む(入力, 値を作る, 接線を作る)?)),
        不正 => Err(バイト列の読み書きError::不正な有無判別値(不正).into()),
    }
}

fn try_キーlistを読む<値: チャンネルの値, const 成分数: usize>(
    入力: &mut 読取位置<'_>,
    値を作る: fn([f32; 成分数]) -> Result<値, シーン内容の読み書きError>,
    接線を作る: fn([f32; 成分数]) -> Result<値::接線, シーン内容の読み書きError>,
) -> Result<Vec<実行用のキー<値>>, シーン内容の読み書きError> {
    let 最小要素長 = 時刻長 + 単精度長 * 成分数 * 3 + 区間の式の判別値長;
    let 件数 = 入力.try_件数(最小要素長)?;
    if 件数 == 0 {
        return Err(アニメーションの読み書きError::キーフレームなし.into());
    }
    let mut キーlist = Vec::with_capacity(件数);
    for _ in 0..件数 {
        キーlist.push(try_キーを読む(入力, 値を作る, 接線を作る)?);
    }
    Ok(キーlist)
}

fn try_キーを読む<値: チャンネルの値, const 成分数: usize>(
    入力: &mut 読取位置<'_>,
    値を作る: fn([f32; 成分数]) -> Result<値, シーン内容の読み書きError>,
    接線を作る: fn([f32; 成分数]) -> Result<値::接線, シーン内容の読み書きError>,
) -> Result<実行用のキー<値>, シーン内容の読み書きError> {
    let 時刻 = try_時刻を読む(入力)?;
    let キーの値 = 値を作る(try_成分を読む(入力)?)?;
    let 入りの接線 = 接線を作る(try_成分を読む(入力)?)?;
    let 出の接線 = 接線を作る(try_成分を読む(入力)?)?;
    let 次の区間の式 = 区間の式のタグ::try_判別値から区間の式を読む::<値>(入力.try_u8()?)?;
    Ok(実行用のキー::from時刻と値と入りと出の接線と次の区間の式kind(時刻, キーの値, 入りの接線, 出の接線, 次の区間の式))
}

/// @explain クリップの中の時刻1つを、符号付き64ビット整数のフリック数として読む。長さとキーの時刻が使う。
pub(super) fn try_時刻を読む(入力: &mut 読取位置<'_>) -> Result<クリップの中の時刻, バイト列の読み書きError> {
    let フリック数 = i64::from_le_bytes(入力.try_u64()?.to_le_bytes());
    Ok(クリップの中の時刻::fromタイムラインの時間差(タイムラインの時間差::fromフリック数(フリック数)))
}
