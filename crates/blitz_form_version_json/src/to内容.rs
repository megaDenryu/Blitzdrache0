//! 本体に、読み書きする組の欄を付けて、JSON にする手続き。

use blitz_editor_core::読み書きする保存の形のバージョン;
use serde::Serialize;

use crate::jsonの書き方def::JSONの書き方;
use crate::組つきで書く形def::組つきで書く形;
use crate::組の欄def::組の欄;

/// 本体に、読み書きする組の欄を付けて、指定の書き方の JSON にする。
pub fn try_to内容<形: Serialize>(読み書きするバージョン: 読み書きする保存の形のバージョン, 形: &形, 書き方: JSONの書き方) -> serde_json::Result<Vec<u8>> {
    let 書く形 = 組つきで書く形 {
        組: 組の欄::from保存の形のバージョン(読み書きするバージョン.書き込むバージョン()),
        本体: 形,
    };
    match 書き方 {
        JSONの書き方::整形 => serde_json::to_vec_pretty(&書く形),
        JSONの書き方::改行つき1行 => {
            let mut 行 = serde_json::to_vec(&書く形)?;
            行.push(b'\n');
            Ok(行)
        }
    }
}
