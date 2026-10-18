//! アニメーションクリップとTRSキーフレームを書く。

#[path = "animation/channel.rs"]
mod channel;

use blitz_math::クォータニオン;

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::書込先;
use crate::asset::{アニメーションクリップdef::アニメーションクリップ, 軸ごとの倍率def::軸ごとの倍率};

pub(crate) fn try_一覧を書く(出力: &mut 書込先, 一覧: &[アニメーションクリップ], ジョイント数: Option<usize>) -> Result<(), アセットの実行時形式の読み書きError> {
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
    if クリップ.ジョイントチャンネル一覧().len() != ジョイント数 {
        return Err(アセットの実行時形式の読み書きError::アニメーションジョイント数不一致 {
            チャンネル数: クリップ.ジョイントチャンネル一覧().len(),
            ジョイント数,
        });
    }
    出力.try_件数(クリップ.名前().len())?;
    出力.バイト列(クリップ.名前().as_bytes());
    let 継続秒 = クリップ.継続秒().値();
    出力.try_f32(継続秒)?;
    出力.try_件数(ジョイント数)?;
    for チャンネル in クリップ.ジョイントチャンネル一覧() {
        channel::try_書く(出力, チャンネル.平行移動.as_ref(), 継続秒, |位置| [位置.x().値(), 位置.y().値(), 位置.z().値()])?;
        channel::try_書く(出力, チャンネル.回転.as_ref(), 継続秒, クォータニオン::境界用xyzw配列)?;
        channel::try_書く(出力, チャンネル.スケール.as_ref(), 継続秒, 軸ごとの倍率::境界用xyz配列)?;
    }
    Ok(())
}
