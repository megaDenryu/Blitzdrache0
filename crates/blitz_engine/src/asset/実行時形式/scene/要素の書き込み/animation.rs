//! アニメーションクリップとTRSキーフレームを書く。

#[path = "animation/channel.rs"]
mod channel;

use crate::asset::実行時形式::{アニメーションの読み書きError, シーン内容の読み書きError};
use blitz_math::{クォータニオン, 位置, 軸ごとの倍率};

use super::super::bytes::書込先;
use crate::asset::アニメーションクリップdef::アニメーションクリップ;

pub(crate) fn try_一覧を書く(出力: &mut 書込先, 一覧: &[アニメーションクリップ], ジョイント数: Option<usize>) -> Result<(), シーン内容の読み書きError> {
    出力.try_件数(一覧.len())?;
    for クリップ in 一覧 {
        try_クリップを書く(出力, クリップ, ジョイント数)?;
    }
    Ok(())
}

fn try_クリップを書く(出力: &mut 書込先, クリップ: &アニメーションクリップ, ジョイント数: Option<usize>) -> Result<(), シーン内容の読み書きError> {
    let Some(ジョイント数) = ジョイント数 else {
        return Err(アニメーションの読み書きError::スキンなしアニメーション.into());
    };
    if クリップ.ジョイントチャンネル一覧().len() != ジョイント数 {
        return Err(アニメーションの読み書きError::アニメーションジョイント数不一致 {
            チャンネル数: クリップ.ジョイントチャンネル一覧().len(),
            ジョイント数,
        }
        .into());
    }
    出力.try_件数(クリップ.名前().len())?;
    出力.バイト列(クリップ.名前().as_bytes());
    出力.try_f32(クリップ.継続秒().値())?;
    出力.try_件数(ジョイント数)?;
    for チャンネル in クリップ.ジョイントチャンネル一覧() {
        channel::try_書く(出力, チャンネル.平行移動.as_ref(), 位置::境界用xyz配列)?;
        channel::try_書く(出力, チャンネル.回転.as_ref(), クォータニオン::境界用xyzw配列)?;
        channel::try_書く(出力, チャンネル.スケール.as_ref(), 軸ごとの倍率::境界用xyz配列)?;
    }
    Ok(())
}
