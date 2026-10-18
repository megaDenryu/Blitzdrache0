//! 1つの任意キーフレームチャンネルを書く。時刻列と値列の長さと昇順は`チャンネル::try_new`が保証するため、ここではクリップの継続秒との関係だけを確かめる。

use super::super::super::super::アセットの実行時形式の読み書きError;
use super::super::super::bytes::書込先;
use crate::asset::{キーフレームのチャンネル::チャンネル, 補間方式::補間Kind};

pub(super) fn try_書く<値, const 成分数: usize>(
    出力: &mut 書込先, チャンネル: Option<&チャンネル<値>>, 継続秒: f32, 値の成分: impl Fn(&値) -> [f32; 成分数]
) -> Result<(), アセットの実行時形式の読み書きError> {
    let Some(チャンネル) = チャンネル else {
        出力.u8(0);
        return Ok(());
    };
    check継続秒との関係(チャンネル, 継続秒)?;
    出力.u8(1);
    出力.u8(match チャンネル.補間() {
        補間Kind::ステップ => 0,
        補間Kind::線形 => 1,
    });
    出力.try_件数(チャンネル.時刻列().len())?;
    for 時刻 in チャンネル.時刻列() {
        出力.try_f32(時刻.値())?;
    }
    for 値 in チャンネル.値列() {
        for 成分 in 値の成分(値) {
            出力.try_f32(成分)?;
        }
    }
    Ok(())
}

fn check継続秒との関係<値>(チャンネル: &チャンネル<値>, 継続秒: f32) -> Result<(), アセットの実行時形式の読み書きError> {
    let (Some(最初), Some(最後)) = (チャンネル.時刻列().first(), チャンネル.時刻列().last()) else {
        return Err(アセットの実行時形式の読み書きError::キーフレームなし);
    };
    if 最初.値() < 0.0 {
        return Err(アセットの実行時形式の読み書きError::キーフレーム時刻順序違反);
    }
    if 最後.値() > 継続秒 {
        return Err(アセットの実行時形式の読み書きError::キーフレーム時刻範囲外);
    }
    Ok(())
}
