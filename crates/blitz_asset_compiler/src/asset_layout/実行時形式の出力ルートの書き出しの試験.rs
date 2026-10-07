//! 実行時形式の出力ルートの書き出しが、置き場のディレクトリを作らないことを確かめる。置き場を作るのは `作る` だけである。
#![allow(clippy::unwrap_used)]

use super::runtime_output_root::実行時形式の出力ルート;

#[test]
fn 無いディレクトリを指す出力ルートへの書き出しは失敗しディレクトリを作らない() {
    let パス = std::env::temp_dir().join(format!("blitz_output_missing_{}", std::process::id())).join("無い置き場");
    let _ = std::fs::remove_dir_all(&パス);
    let ルート = 実行時形式の出力ルート::ディレクトリを作らずに指す(パス.clone()).unwrap();

    assert!(ルート.実行時カタログを書き出す(b"catalog").is_err());
    assert!(ルート.チャンク目録を書き出す(b"directory", 0).is_err());

    assert!(!パス.exists());
}
