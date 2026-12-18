//! @explain @contract @see 版7までの1つの成分のチャンネルを、秒で書いたチャンネルとして読む。並びは、有無の1バイト・補間の1バイト(0がステップ、1が線形)・キーの数・秒の時刻の列・値の列である。
//! 時刻の順と範囲は、秒で書いたキーの列から作る関数(`アニメーションクリップ::try_from秒で書いたキーの列`)が検査する。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版3」

use crate::asset::実行時形式::{アニメーションの読み書きError, シーン内容の読み書きError, バイト列の読み書きError};
use crate::asset::{チャンネルの値, 秒で書いたキーの補間, 秒で書いたチャンネル};
use blitz_math::秒;

use super::super::super::bytes::読取位置;
use super::成分の読み取り::try_成分を読む;

const 時刻長: usize = 4;
const 単精度長: usize = 4;

pub(super) fn try_読む<値: チャンネルの値, const 成分数: usize>(
    入力: &mut 読取位置<'_>,
    値を作る: fn([f32; 成分数]) -> Result<値, シーン内容の読み書きError>,
) -> Result<Option<秒で書いたチャンネル<値>>, シーン内容の読み書きError> {
    match 入力.try_u8()? {
        0 => Ok(None),
        1 => {
            let 補間 = try_補間を読む::<値>(入力.try_u8()?)?;
            let 件数 = 入力.try_件数(時刻長 + 単精度長 * 成分数)?;
            if 件数 == 0 {
                return Err(アニメーションの読み書きError::キーフレームなし.into());
            }
            let 時刻list = try_時刻listを読む(入力, 件数)?;
            let mut 値list = Vec::with_capacity(件数);
            for _ in 0..件数 {
                値list.push(値を作る(try_成分を読む(入力)?)?);
            }
            Ok(Some(秒で書いたチャンネル::from時刻listと値listと補間(時刻list, 値list, 補間)))
        }
        不正 => Err(バイト列の読み書きError::不正な有無判別値(不正).into()),
    }
}

fn try_補間を読む<値: チャンネルの値>(種別: u8) -> Result<秒で書いたキーの補間<値::接線>, アニメーションの読み書きError> {
    match 種別 {
        0 => Ok(秒で書いたキーの補間::ステップ),
        1 => Ok(秒で書いたキーの補間::線形),
        不正 => Err(アニメーションの読み書きError::未知の補間種別(不正)),
    }
}

fn try_時刻listを読む(入力: &mut 読取位置<'_>, 件数: usize) -> Result<Vec<秒>, バイト列の読み書きError> {
    let mut 時刻list = Vec::with_capacity(件数);
    for _ in 0..件数 {
        時刻list.push(秒::new(入力.try_f32()?));
    }
    Ok(時刻list)
}
