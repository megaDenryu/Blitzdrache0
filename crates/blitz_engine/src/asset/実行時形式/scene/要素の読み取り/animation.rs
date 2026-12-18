//! @explain @see アニメーションクリップの名前・長さ・ループするか・ジョイント別のTRSのキーを、版8の並びで読む。
//! 秒の時刻と値だけを持つ版7までの並びは、`旧版のアニメーションの読み取り` が読んで最新のクリップへ写す。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版8」

#[path = "animation/channel.rs"]
mod channel;
#[path = "animation/成分の読み取り.rs"]
mod 成分の読み取り;
#[path = "animation/旧版のアニメーションの読み取り.rs"]
mod 旧版のアニメーションの読み取り;
#[path = "animation/旧版のチャンネルの読み取り.rs"]
mod 旧版のチャンネルの読み取り;

use crate::asset::実行時形式::{アニメーションの読み書きError, シーン内容の読み書きError, バイト列の読み書きError};
use crate::asset::{アニメーションクリップ, クリップの時刻の範囲, ジョイントのキーの組, スキンデータdef::スキンデータ};

use super::super::bytes::読取位置;

pub(in crate::asset::実行時形式::scene) use 旧版のアニメーションの読み取り::try_一覧を読む as try_旧版の一覧を読む;

/// @explain アニメーションの節を読む工程の署名。版ごとの組み立てが、その形式バージョンの並びを読む工程をこの形で受け取る。
pub(in crate::asset::実行時形式::scene) type アニメーション一覧を読む工程 = fn(&mut 読取位置<'_>, Option<&スキンデータ>) -> Result<Vec<アニメーションクリップ>, シーン内容の読み書きError>;

pub(in crate::asset::実行時形式) const クリップ最小長: usize = 17; // 名前の長さ4 + クリップの長さ8 + ループするか1 + ジョイント数4
const 文字バイト長: usize = 1;
const ジョイントチャンネル最小長: usize = 3;

pub(in crate::asset::実行時形式::scene) fn try_アニメーション一覧を読む(入力: &mut 読取位置<'_>, スキン: Option<&スキンデータ>) -> Result<Vec<アニメーションクリップ>, シーン内容の読み書きError> {
    let クリップ数 = 入力.try_件数(クリップ最小長)?;
    if クリップ数 > 0 && スキン.is_none() {
        return Err(アニメーションの読み書きError::スキンなしアニメーション.into());
    }
    let ジョイント数 = スキン.map_or(0, |値| 値.ジョイント一覧.len());
    let mut 一覧 = Vec::with_capacity(クリップ数);
    for _ in 0..クリップ数 {
        一覧.push(try_クリップを読む(入力, ジョイント数)?);
    }
    Ok(一覧)
}

pub(in crate::asset::実行時形式) fn try_クリップを読む(入力: &mut 読取位置<'_>, ジョイント数: usize) -> Result<アニメーションクリップ, シーン内容の読み書きError> {
    let 名前長 = 入力.try_件数(文字バイト長)?;
    let 名前 = std::str::from_utf8(入力.try_バイト列(名前長)?).map_err(|_| バイト列の読み書きError::不正な文字列)?.to_owned();
    let 長さ = channel::try_時刻を読む(入力)?;
    let ループするか = try_ループするかを読む(入力)?;
    let チャンネル数 = 入力.try_件数(ジョイントチャンネル最小長)?;
    if チャンネル数 != ジョイント数 {
        return Err(アニメーションの読み書きError::アニメーションジョイント数不一致 { チャンネル数, ジョイント数 }.into());
    }
    let mut ジョイントのキーの組list = Vec::with_capacity(チャンネル数);
    for _ in 0..チャンネル数 {
        ジョイントのキーの組list.push(try_ジョイントのキーの組を読む(入力)?);
    }
    let 範囲 = クリップの時刻の範囲::try_from長さとループするか(長さ, ループするか)?;
    Ok(アニメーションクリップ::try_fromジョイントごとのキー(名前, 範囲, ジョイントのキーの組list)?)
}

fn try_ループするかを読む(入力: &mut 読取位置<'_>) -> Result<bool, バイト列の読み書きError> {
    match 入力.try_u8()? {
        0 => Ok(false),
        1 => Ok(true),
        不正 => Err(バイト列の読み書きError::不正な有無判別値(不正)),
    }
}

fn try_ジョイントのキーの組を読む(入力: &mut 読取位置<'_>) -> Result<ジョイントのキーの組, シーン内容の読み書きError> {
    Ok(ジョイントのキーの組::from成分(
        channel::try_読む(入力, 成分の読み取り::try_平行移動を作る, 成分の読み取り::try_平行移動の接線を作る)?,
        channel::try_読む(入力, 成分の読み取り::try_回転を作る, 成分の読み取り::try_回転の接線を作る)?,
        channel::try_読む(入力, 成分の読み取り::try_スケールを作る, 成分の読み取り::try_スケールの接線を作る)?,
    ))
}
