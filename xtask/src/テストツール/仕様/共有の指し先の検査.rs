//! 共有の指し先の検査の仕様は、不変データが持てる共有の指し先を、共有される不変データを名乗る型を指す標準の表記の `Arc` だけに限り、それ以外を違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const 共有される地図: &str = "pub struct 地図 {\n    つながり: Vec<u8>,\n}\nimpl M共有される不変Data for 地図 {}\n";

// 地図を1つのフィールドで持つ規則の定義。`型の表記` がフィールドの型である。
fn 地図を持つ規則(型の表記: &str) -> String {
    format!("{共有される地図}#[derive(Clone)]\npub struct 規則 {{\n    地図: {型の表記},\n}}\nimpl M不変Data for 規則 {{}}\nimpl MStateMachineReadOnlyInput for 規則 {{}}\n")
}

#[test]
fn 共有される不変データを名乗らない型を指すarcは違反にする() {
    let 内容 = format!("{}pub struct 名簿 {{\n    人数: u8,\n}}\n", 地図を持つ規則("Arc<名簿>"));
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &内容)]);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("M不変Data `規則` の定義の `Arc<名簿>` の中身 `名簿` が `M共有される不変Data` を名乗っていない"));
}

#[test]
fn 共有される不変データを借りる参照とrcは違反にする() {
    let 借りる = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &地図を持つ規則("&地図"))]);
    assert_eq!(借りる.len(), 1, "{借りる:?}");
    assert!(借りる[0].contains("の定義は参照(&)を持てません"));
    let 数える = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &地図を持つ規則("Rc<地図>"))]);
    assert_eq!(数える.len(), 1, "{数える:?}");
    assert!(数える[0].contains("の定義は共有の指し先 `Rc` を持てません"));
}

#[test]
fn weakと列挙の選択肢の中のrcは違反にする() {
    let 弱い = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &地図を持つ規則("Weak<地図>"))]);
    assert_eq!(弱い.len(), 1, "{弱い:?}");
    assert!(弱い[0].contains("`規則` の定義は共有の指し先 `Weak` を持てません"));
    let 内容 = format!("{共有される地図}pub enum 事 {{\n    起きた(Rc<地図>),\n}}\nimpl M不変Data for 事 {{}}\nimpl MModelEvent for 事 {{}}\n");
    let 選択肢 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &内容)]);
    assert_eq!(選択肢.len(), 1, "{選択肢:?}");
    assert!(選択肢[0].contains("`事` の定義は共有の指し先 `Rc` を持てません"));
}

#[test]
fn 標準でない修飾のarcは中身が共有される不変データでも違反にする() {
    for (型の表記, 書かれた文字列) in [("別の::Arc<地図>", "別の::Arc"), ("::std::sync::Arc<地図>", "::std::sync::Arc")] {
        let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &地図を持つ規則(型の表記))]);
        assert_eq!(説明一覧.len(), 1, "{型の表記}: {説明一覧:?}");
        assert!(説明一覧[0].contains(&format!("`規則` の定義の `{書かれた文字列}` は標準の `Arc` と読めない")), "{説明一覧:?}");
    }
}

#[test]
fn 中身を1つの名前として読めないarcは違反にする() {
    let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &地図を持つ規則("Arc<Vec<地図>>"))]);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("の中身を1つの名前として読めない"));
}
