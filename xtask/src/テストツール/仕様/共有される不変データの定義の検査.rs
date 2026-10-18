//! 共有される不変データ(`M共有される不変Data`)の定義の仕様は、名乗る型自身にも純粋データ規約を当て、不変データと同時に名乗ることを違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const 共有される地図: &str = "pub struct 地図 {\n    つながり: Vec<u8>,\n}\nimpl M共有される不変Data for 地図 {}\n";

#[test]
fn 共有される不変データを名乗る型自身も共有を名乗らない型を指すarcを持てない() {
    let 内容 = "pub struct 名簿 {\n    人数: u8,\n}\npub struct 地図 {\n    名簿: Arc<名簿>,\n}\nimpl M共有される不変Data for 地図 {}\n";
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", 内容)]);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("M共有される不変Data `地図` の定義の `Arc<名簿>` の中身 `名簿` が `M共有される不変Data` を名乗っていない"));
}

#[test]
fn 共有される不変データを名乗る型自身も内部可変性を持てない() {
    let 内容 = "pub struct 地図 {\n    数: RefCell<u8>,\n}\nimpl M共有される不変Data for 地図 {}\n";
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", 内容)]);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("M共有される不変Data `地図` の定義は内部可変性 `RefCell` を持てません"));
}

#[test]
fn 不変データと共有される不変データを同時に名乗る型は違反にする() {
    let 内容 = format!("{共有される地図}impl M不変Data for 地図 {{}}\n");
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &内容)]);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("M共有される不変Data `地図` は `M不変Data` も名乗っている"));
}
