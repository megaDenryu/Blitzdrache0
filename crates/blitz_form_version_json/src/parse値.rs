//! JSON の値から、バージョンを読む手続き。

use blitz_editor_core::保存の形のバージョン;
use serde::Deserialize;
use serde_json::Value;

use crate::バージョンの欄def::バージョンの欄;

/// JSON の値(オブジェクト)から、保存の形のバージョンを読む。判定はしない。バージョンのキーと読み方は、内容(バイト列)から読むときと同じである。形に合わなければ断る。
/// 配列かオブジェクトかで形式を見分けるため、仕様データを読む処理で使う。
pub fn try_parse値(値: &Value) -> Result<保存の形のバージョン, serde_json::Error> {
    Ok(バージョンの欄::deserialize(値)?.to保存の形のバージョン())
}
