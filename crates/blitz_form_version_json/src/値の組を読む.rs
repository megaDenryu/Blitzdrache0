//! JSON の値から、組を読む手続き。

use blitz_editor_core::保存の形のバージョン;
use serde::Deserialize;
use serde_json::Value;

use crate::組の欄def::組の欄;

/// JSON の値(オブジェクト)から、保存の形のバージョンの組を読む。判定はしない。組の鍵と読み方は、内容(バイト列)から読むときと同じである。形に合わなければ断る。
/// 配列かオブジェクトかで形式を見分ける、仕様データの読み方が使う。
pub fn try_parse値の保存の形のバージョン(値: &Value) -> Result<保存の形のバージョン, serde_json::Error> {
    Ok(組の欄::deserialize(値)?.to保存の形のバージョン())
}
