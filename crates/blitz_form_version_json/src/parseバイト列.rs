//! JSON のバイト列からバージョンを先に確認して本体を読み取る処理。

use blitz_editor_core::{保存の形のバージョンの確認Error, 読み書きする保存の形のバージョン};
use serde::de::DeserializeOwned;

use crate::バージョンの欄def::バージョンの欄;

/// JSON のバイト列からバージョンを先に確認し、本体を読み取る。想定するバージョンと異なる場合は、本体を読まずにバージョン確認のエラーを返す。バージョンの欄は本体の型に定義されていないため読み飛ばされる。
pub fn try_parse_jsonバイト列<形, エラー>(読み書きするバージョン: 読み書きする保存の形のバージョン, jsonバイト列: &[u8]) -> Result<形, エラー>
where
    形: DeserializeOwned,
    エラー: From<serde_json::Error> + From<保存の形のバージョンの確認Error>,
{
    let 読んだバージョン = serde_json::from_slice::<バージョンの欄>(jsonバイト列)?.to保存の形のバージョン();
    読み書きするバージョン.check読み込み可能(読んだバージョン)?;
    Ok(serde_json::from_slice(jsonバイト列)?)
}
