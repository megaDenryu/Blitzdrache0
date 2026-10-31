//! カタログに世界級の遠景があるときだけ読み、永続束の入力へ変換する。

use blitz_engine::{アセットID, カタログ, シーンデータ, 実行時シーンのファイル};

use super::起動時シーンの所有チャンク;
use crate::動いている世界::動いている世界Error;
use blitz_scene_conversion::{try_to束の描画入力, シーンを描画入力へ写す材料, 描画対象の並べ方, 束の描画入力};

pub(in crate::動いている世界) fn try_遠景を読み込んで変換する(カタログ: &カタログ, 材料: シーンを描画入力へ写す材料<'_>) -> Result<Option<(シーンデータ, 束の描画入力)>, 動いている世界Error> {
    let id = アセットID::try_new(blitz_engine::高さ場::世界の遠景地形の安定IDの文字列)?;
    let Some(ファイル) = 実行時シーンのファイル::fromカタログの安定id(カタログ, &id) else {
        return Ok(None);
    };
    let シーン = ファイル.try_読み込む().map_err(動いている世界Error::シーン読込失敗)?;
    let 入力 = try_to束の描画入力(&シーン, 描画対象の並べ方::そのまま読む(), 起動時シーンの所有チャンク, 材料)?;
    Ok(Some((シーン, 入力)))
}
