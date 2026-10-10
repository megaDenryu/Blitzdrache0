//! 実行時形式の出力ルートの書き出しが、置き場のディレクトリを作らないことを確かめる。置き場を作るのは `作る` だけである。
#![allow(clippy::unwrap_used)]

use super::runtime_output_root::実行時形式の出力ルート;

#[test]
fn 無いディレクトリを指す出力ルートへの書き出しは失敗しディレクトリを作らない() {
    let 試験の置き場 = crate::試験の置き場::作り直す("output_missing");
    let 無い置き場 = crate::試験の置き場::作らない子のディレクトリ(&試験の置き場, "無い置き場");
    let ルート = 実行時形式の出力ルート::ディレクトリを作らずに指す(無い置き場.clone());

    assert!(ルート.try_実行時カタログを書き出す(b"catalog").is_err());
    assert!(ルート.try_チャンク目録を書き出す(b"directory", 0).is_err());

    assert!(!無い置き場.在るか());
    試験の置き場.try_中身ごと消す().unwrap();
}
