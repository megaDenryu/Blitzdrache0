//! 1つの任意キーフレームチャンネルを検証して読む。

use blitz_math::秒;

use super::super::super::super::アセットの実行時形式の読み書きError;
use super::super::super::bytes::読取位置;
use crate::asset::{キーフレームのチャンネル::チャンネル, 補間方式::補間Kind};

const 時刻長: usize = 4;

pub(super) fn try_読む<値>(
    入力: &mut 読取位置<'_>,
    値バイト長: usize,
    継続秒: f32,
    mut 値を読む: impl FnMut(&mut 読取位置<'_>) -> Result<値, アセットの実行時形式の読み書きError>,
) -> Result<Option<チャンネル<値>>, アセットの実行時形式の読み書きError> {
    match 入力.try_u8()? {
        0 => Ok(None),
        1 => {
            let 補間 = try_補間を読む(入力.try_u8()?)?;
            let 最小要素長 = 時刻長.checked_add(値バイト長).ok_or(アセットの実行時形式の読み書きError::長さ表現不能)?;
            let 件数 = 入力.try_件数(最小要素長)?;
            if 件数 == 0 {
                return Err(アセットの実行時形式の読み書きError::キーフレームなし);
            }
            let 時刻列 = try_時刻列を読む(入力, 件数, 継続秒)?;
            let mut 値列 = Vec::with_capacity(件数);
            for _ in 0..件数 {
                値列.push(値を読む(入力)?);
            }
            Ok(Some(チャンネル::try_new(時刻列, 値列, 補間)?))
        }
        不正 => Err(アセットの実行時形式の読み書きError::不正な有無判別値(不正)),
    }
}

fn try_補間を読む(種別: u8) -> Result<補間Kind, アセットの実行時形式の読み書きError> {
    match 種別 {
        0 => Ok(補間Kind::ステップ),
        1 => Ok(補間Kind::線形),
        不正 => Err(アセットの実行時形式の読み書きError::未知の補間種別(不正)),
    }
}

fn try_時刻列を読む(入力: &mut 読取位置<'_>, 件数: usize, 継続秒: f32) -> Result<Vec<秒>, アセットの実行時形式の読み書きError> {
    let mut 時刻列 = Vec::with_capacity(件数);
    for _ in 0..件数 {
        時刻列.push(秒::new(入力.try_f32()?));
    }
    check継続秒との関係(&時刻列, 継続秒)?;
    Ok(時刻列)
}

/// 時刻列の昇順は`チャンネル::try_new`が確かめるため、ここでは最初の時刻が負でないことと、最後の時刻がクリップの継続秒を超えないことだけを確かめる。
fn check継続秒との関係(時刻列: &[秒], 継続秒: f32) -> Result<(), アセットの実行時形式の読み書きError> {
    if 時刻列.first().is_some_and(|最初| 最初.値() < 0.0) {
        return Err(アセットの実行時形式の読み書きError::キーフレーム時刻順序違反);
    }
    if 時刻列.last().is_some_and(|最後| 最後.値() > 継続秒) {
        return Err(アセットの実行時形式の読み書きError::キーフレーム時刻範囲外);
    }
    Ok(())
}
