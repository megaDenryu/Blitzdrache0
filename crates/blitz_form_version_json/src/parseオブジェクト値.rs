//! JSON の値から、保存の形のバージョンを読む手続き。

use blitz_editor_core::保存の形のバージョン;
use serde::Deserialize;
use serde_json::Value;

use crate::バージョンの欄def::バージョンの欄;

/// JSON の値(オブジェクト)から、保存の形のバージョンを読む。読み書きできるバージョンかの判定はしない。バージョンのキーと読み方は、JSON のバイト列から読むときと同じである。形に合わなければ断る。
/// 配列かオブジェクトかで形式を見分けるため、仕様データを読む処理がこの関数を使う。
pub fn try_parse_json値(json値: &Value) -> Result<保存の形のバージョン, serde_json::Error> {
    Ok(バージョンの欄::deserialize(json値)?.to保存の形のバージョン())
}
