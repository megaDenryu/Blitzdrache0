//! 1つの任意キーフレームチャンネルを書く。時刻列と値列の長さと昇順は`チャンネル::try_new`が、クリップの継続秒との関係は`アニメーションクリップ::try_new`が保証するため、ここでは時刻列が空でないことだけを確かめる。

use super::super::super::bytes::書込先;
use crate::asset::実行時形式::{アニメーションの読み書きError, シーン内容の読み書きError};
use crate::asset::{キーフレームのチャンネル::チャンネル, 補間方式::補間Kind};

pub(super) fn try_書く<値, const 成分数: usize>(出力: &mut 書込先, チャンネル: Option<&チャンネル<値>>, 値の成分: impl Fn(&値) -> [f32; 成分数]) -> Result<(), シーン内容の読み書きError> {
    let Some(チャンネル) = チャンネル else {
        出力.u8(0);
        return Ok(());
    };
    if チャンネル.時刻列().is_empty() {
        return Err(アニメーションの読み書きError::キーフレームなし.into());
    }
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
