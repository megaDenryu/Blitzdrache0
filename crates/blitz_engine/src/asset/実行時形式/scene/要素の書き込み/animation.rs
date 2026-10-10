//! アニメーションクリップとTRSキーフレームを書く。

#[path = "animation/channel.rs"]
mod channel;

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::書込先;
use crate::asset::アニメーションクリップdef::アニメーションクリップ;

pub(in crate::asset::実行時形式::scene) fn try_一覧を書く(出力: &mut 書込先, 一覧: &[アニメーションクリップ], ジョイント数: Option<usize>) -> Result<(), アセットの実行時形式の読み書きError> {
    出力.try_件数(一覧.len())?;
    for クリップ in 一覧 {
        try_クリップを書く(出力, クリップ, ジョイント数)?;
    }
    Ok(())
}

fn try_クリップを書く(出力: &mut 書込先, クリップ: &アニメーションクリップ, ジョイント数: Option<usize>) -> Result<(), アセットの実行時形式の読み書きError> {
    let Some(ジョイント数) = ジョイント数 else {
        return Err(アセットの実行時形式の読み書きError::スキンなしアニメーション);
    };
    if クリップ.ジョイントチャンネル一覧.len() != ジョイント数 {
        return Err(アセットの実行時形式の読み書きError::アニメーションジョイント数不一致 {
            チャンネル数: クリップ.ジョイントチャンネル一覧.len(),
            ジョイント数,
        });
    }
    出力.try_件数(クリップ.名前.len())?;
    出力.バイト列(クリップ.名前.as_bytes());
    let 継続秒 = クリップ.継続秒.値();
    if 継続秒 < 0.0 || !継続秒.is_finite() {
        return Err(アセットの実行時形式の読み書きError::アニメーション継続秒不正);
    }
    出力.try_f32(継続秒)?;
    出力.try_件数(ジョイント数)?;
    for チャンネル in &クリップ.ジョイントチャンネル一覧 {
        channel::try_書く(出力, チャンネル.平行移動.as_ref(), 継続秒)?;
        channel::try_書く(出力, チャンネル.回転.as_ref(), 継続秒)?;
        channel::try_書く(出力, チャンネル.スケール.as_ref(), 継続秒)?;
    }
    Ok(())
}
