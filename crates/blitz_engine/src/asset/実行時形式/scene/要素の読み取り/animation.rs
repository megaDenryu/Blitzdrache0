//! アニメーションクリップの名前、継続秒、ジョイント別TRSを読む。

#[path = "animation/channel.rs"]
mod channel;

use blitz_math::{クォータニオン, ローカル, 位置, 秒};

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::読取位置;
use crate::asset::{
    アニメーションクリップdef::アニメーションクリップ, ジョイントアニメーションチャンネルdef::ジョイントアニメーションチャンネル, スキンデータdef::スキンデータ, 軸ごとの倍率def::軸ごとの倍率, 静的TRSの生成errordef::静的TRSの生成Error,
};

const クリップ最小長: usize = 15;
const 文字バイト長: usize = 1;
const ジョイントチャンネル最小長: usize = 3;
const 三成分値長: usize = 12;
const 四成分値長: usize = 16;

pub(in crate::asset::実行時形式::scene) fn try_一覧を読む(入力: &mut 読取位置<'_>, スキン: Option<&スキンデータ>) -> Result<Vec<アニメーションクリップ>, アセットの実行時形式の読み書きError> {
    let クリップ数 = 入力.try_件数(クリップ最小長)?;
    if クリップ数 > 0 && スキン.is_none() {
        return Err(アセットの実行時形式の読み書きError::スキンなしアニメーション);
    }
    let ジョイント数 = スキン.map_or(0, |値| 値.ジョイント一覧.len());
    let mut 一覧 = Vec::with_capacity(クリップ数);
    for _ in 0..クリップ数 {
        一覧.push(try_クリップを読む(入力, ジョイント数)?);
    }
    Ok(一覧)
}

fn try_クリップを読む(入力: &mut 読取位置<'_>, ジョイント数: usize) -> Result<アニメーションクリップ, アセットの実行時形式の読み書きError> {
    let 名前長 = 入力.try_件数(文字バイト長)?;
    let 名前 = std::str::from_utf8(入力.try_バイト列(名前長)?).map_err(|_| アセットの実行時形式の読み書きError::不正な文字列)?.to_owned();
    let 継続秒 = 入力.try_f32()?;
    let チャンネル数 = 入力.try_件数(ジョイントチャンネル最小長)?;
    if チャンネル数 != ジョイント数 {
        return Err(アセットの実行時形式の読み書きError::アニメーションジョイント数不一致 { チャンネル数, ジョイント数 });
    }
    let mut ジョイントチャンネル一覧 = Vec::with_capacity(チャンネル数);
    for _ in 0..チャンネル数 {
        ジョイントチャンネル一覧.push(ジョイントアニメーションチャンネル {
            平行移動: channel::try_読む(入力, 三成分値長, 継続秒, try_平行移動を読む)?,
            回転: channel::try_読む(入力, 四成分値長, 継続秒, try_回転を読む)?,
            スケール: channel::try_読む(入力, 三成分値長, 継続秒, try_スケールを読む)?,
        });
    }
    Ok(アニメーションクリップ::try_new(名前, 秒::new(継続秒), ジョイントチャンネル一覧)?)
}

fn try_平行移動を読む(入力: &mut 読取位置<'_>) -> Result<位置<ローカル>, アセットの実行時形式の読み書きError> {
    位置::try_fromxyz配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?]).map_err(|_| アセットの実行時形式の読み書きError::キーフレームの値が不正(静的TRSの生成Error::平行移動が非有限))
}

fn try_回転を読む(入力: &mut 読取位置<'_>) -> Result<クォータニオン<ローカル, ローカル>, アセットの実行時形式の読み書きError> {
    let [x, y, z, w] = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
    クォータニオン::try_from単位長の成分(x, y, z, w).map_err(|_| アセットの実行時形式の読み書きError::キーフレームの値が不正(静的TRSの生成Error::回転が不正))
}

fn try_スケールを読む(入力: &mut 読取位置<'_>) -> Result<軸ごとの倍率, アセットの実行時形式の読み書きError> {
    軸ごとの倍率::try_fromxyz配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?]).map_err(|_| アセットの実行時形式の読み書きError::キーフレームの値が不正(静的TRSの生成Error::スケールが非有限))
}
