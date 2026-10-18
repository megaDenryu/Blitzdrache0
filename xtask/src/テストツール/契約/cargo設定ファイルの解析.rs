//! Cargo.toml の読み取りが、対象を絞った依存節の依存を読み落とさず、白リストの検査を素通りさせないことを確かめる。

use crate::conform::cargo設定ファイルの解析::依存名一覧を取り出す;

#[test]
fn 対象を絞った依存節の依存も白リストの検査に入る() {
    let 内容 = "[dependencies]\nctrlc = \"3\"\n[target.'cfg(windows)'.dependencies]\nwin32job = { workspace = true }\n";
    assert_eq!(依存名一覧を取り出す(内容), vec!["ctrlc".to_string(), "win32job".to_string()]);
}
