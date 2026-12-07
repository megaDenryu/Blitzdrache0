//! JSON の値から保存形式のバージョンを読み取る処理。

use blitz_editor_core::保存の形のバージョン;
use serde::Deserialize;
use serde_json::Value;

use crate::バージョンの欄def::バージョンの欄;

/// JSON の値(オブジェクト)から保存形式のバージョンを読み取る。読み書き可能なバージョンかの判定は行わない。バージョンのキーと読み方は JSON バイト列から読む場合と同じであり、形式に合わなければエラーを返す。
/// 配列かオブジェクトかで形式を見分けるため、仕様データを読む処理がこの関数を使う。
pub fn try_parse_json値(json値: &Value) -> Result<保存の形のバージョン, serde_json::Error> {
    Ok(バージョンの欄::deserialize(json値)?.to保存の形のバージョン())
}
