//! 本体に読み書きするバージョンの欄を付けて JSON のバイト列へ変換する処理。

use blitz_editor_core::読み書きする保存の形のバージョン;
use serde::Serialize;

use crate::jsonの書き方def::JSONの書き方;
use crate::バージョンつきで書く形def::バージョンつきで書く形;
use crate::バージョンの欄def::バージョンの欄;

/// 本体に読み書きするバージョンの欄を付け、指定した書式の JSON バイト列へ変換する。
pub fn try_to_jsonバイト列<形: Serialize>(読み書きするバージョン: 読み書きする保存の形のバージョン, 本体: &形, 書き方: JSONの書き方) -> serde_json::Result<Vec<u8>> {
    let 出力データ = バージョンつきで書く形 {
        バージョン: バージョンの欄::from保存の形のバージョン(読み書きするバージョン.書き込むバージョン()),
        本体,
    };
    match 書き方 {
        JSONの書き方::整形 => serde_json::to_vec_pretty(&出力データ),
        JSONの書き方::改行つき1行 => {
            let mut 行 = serde_json::to_vec(&出力データ)?;
            行.push(b'\n');
            Ok(行)
        }
    }
}
