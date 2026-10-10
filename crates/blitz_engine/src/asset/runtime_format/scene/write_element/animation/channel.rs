//! 1つの任意キーフレームチャンネルを書く。

use super::super::super::super::アセットの実行時形式の読み書きError;
use super::super::super::bytes::書込先;
use crate::asset::{interpolation_kind::補間Kind, keyframe_channel::チャンネル};

pub(super) fn try_書く<const 成分数: usize>(出力: &mut 書込先, チャンネル: Option<&チャンネル<[f32; 成分数]>>, 継続秒: f32) -> Result<(), アセットの実行時形式の読み書きError> {
    let Some(チャンネル) = チャンネル else {
        出力.u8(0);
        return Ok(());
    };
    checkチャンネル(チャンネル, 継続秒)?;
    出力.u8(1);
    出力.u8(match チャンネル.補間 {
        補間Kind::ステップ => 0,
        補間Kind::線形 => 1,
    });
    出力.try_件数(チャンネル.時刻列.len())?;
    for 時刻 in &チャンネル.時刻列 {
        出力.try_f32(時刻.値())?;
    }
    for 値 in &チャンネル.値列 {
        for &成分 in 値 {
            出力.try_f32(成分)?;
        }
    }
    Ok(())
}

fn checkチャンネル<const 成分数: usize>(チャンネル: &チャンネル<[f32; 成分数]>, 継続秒: f32) -> Result<(), アセットの実行時形式の読み書きError> {
    if チャンネル.時刻列.is_empty() {
        return Err(アセットの実行時形式の読み書きError::キーフレームなし);
    }
    if チャンネル.時刻列.len() != チャンネル.値列.len() {
        return Err(アセットの実行時形式の読み書きError::キーフレーム数不一致 {
            時刻数: チャンネル.時刻列.len(),
            値数: チャンネル.値列.len(),
        });
    }
    let mut 前時刻 = None;
    for 時刻 in &チャンネル.時刻列 {
        let 現在 = 時刻.値();
        if !現在.is_finite() || 現在 < 0.0 || 前時刻.is_some_and(|前| 現在 <= 前) {
            return Err(アセットの実行時形式の読み書きError::キーフレーム時刻順序違反);
        }
        if 現在 > 継続秒 {
            return Err(アセットの実行時形式の読み書きError::キーフレーム時刻範囲外);
        }
        前時刻 = Some(現在);
    }
    Ok(())
}
