//! バージョンの組を持つ保存の内容を読み、書き戻すと同じバイト列と値になることを確かめる。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::{保存できるファイル, 保存の内容};
use serde_json::Value;

use crate::仕様データ;

struct 見本 {
    名前: &'static str,
    元のバイト列: &'static [u8],
}

const 見本一覧: [見本; 2] = [
    見本 {
        名前: "仕様データの見本",
        元のバイト列: include_bytes!("見本/移植元の仕様データ.json"),
    },
    見本 {
        名前: "複数のバリアントと値オブジェクトと列挙と行を持つ見本",
        元のバイト列: include_bytes!("見本/複数のバリアントと値オブジェクトと列挙と行を持つ仕様データ.json"),
    },
];

#[test]
fn 仕様データを読んで何も変えずに書くと同じバイト列になる() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 見本一覧 {
        let 期待 = serde_json::to_string_pretty(&serde_json::from_slice::<Value>(見本.元のバイト列).unwrap()).unwrap();
        let ファイル = 仕様データ::try_from保存の内容(&保存の内容::new(見本.元のバイト列.to_vec())).unwrap();
        let 書いた = ファイル.to保存の内容();
        if 書いた.バイト列() != 期待.as_bytes() {
            失敗一覧.push(format!("{}: 書き戻したバイト列がJSONの整形した見本と違う。期待 {期待}・実際 {}", 見本.名前, String::from_utf8_lossy(書いた.バイト列())));
        }
        let 読み戻した = 仕様データ::try_from保存の内容(&書いた).unwrap();
        if 読み戻した != ファイル {
            失敗一覧.push(format!("{}: 書いたものを読み戻すと別の仕様データになる", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
