//! @contract @purpose @see ファイル名らしい文字列の重複の検査が、テストの項目の中のファイル名と、取り込みの括弧の外の文字列を数えず、同じファイルの2つ目以降の文字列を落とさず、組み込みの取り込みの名前を奪う宣言を違反にし、差し込む場所と拡張子だけの雛形を特定のファイルと数えないことを確かめる。
//! 検出の文字列を 1 つの並びで書くとこの検査の対象が自分自身になるため、組み込みの取り込みの名前は分けて連結する。
//! 参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」(ファイル名らしい文字列リテラルが2つ以上のファイルに書かれていないこと)

use std::path::Path;

use crate::conform::ファイル名のリテラルの重複::ファイル内の出現を集める;
use crate::conform::ファイル名のリテラルの重複::組み込みのバイト列の取り込み::ファイル1つを検査する;

fn 文字列一覧(原文: &str) -> Vec<String> {
    ファイル内の出現を集める(原文).into_iter().map(|(文字列, _, _, _)| 文字列).collect()
}

fn 取り込みの引数か(原文: &str, 文字列: &str) -> bool {
    ファイル内の出現を集める(原文).into_iter().any(|(見つけた文字列, _, 引数か, _)| 見つけた文字列 == 文字列 && 引数か)
}

#[test]
fn テストの項目の中のファイル名は数えずその後ろのファイル名は数える() {
    let 原文 = "const 名: &str = \"a.png\";\n#[cfg(test)]\nmod tests {\n    const 見本: &str = \"b.png\";\n}\nconst 後: &str = \"c.png\";";
    let 一覧 = 文字列一覧(原文);
    assert!(一覧.contains(&"a.png".to_string()));
    assert!(!一覧.contains(&"b.png".to_string()));
    assert!(一覧.contains(&"c.png".to_string()), "テストの項目の後ろが打ち切られている");
}

#[test]
fn 取り込みの括弧の中の文字列だけを許可の対象とみなし括弧の外の文字列は対象にしない() {
    let 原文 = "const A: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/a.spv\"));\nconst B: &str = \"b.spv\";";
    assert!(取り込みの引数か(原文, "a.spv"));
    assert!(!取り込みの引数か(原文, "b.spv"));
}

#[test]
fn 同じファイルの中の2つ目以降のファイル名らしい文字列も判定から落とさない() {
    let 原文 = "const A: &[u8] = include_bytes!(\"a.spv\");\nconst B: &str = \"a.spv\";";
    let 出現一覧 = ファイル内の出現を集める(原文);
    assert_eq!(出現一覧.len(), 2, "同じファイルの2つ目の出現が落ちている");
    assert!(出現一覧.iter().any(|(_, _, 引数か, _)| !引数か), "取り込みでない出現が残っていない");
}

struct 奪う宣言の見本 {
    見本の名前: &'static str,
    原文: String,
}

#[test]
fn 組み込みの取り込みの名前を奪う宣言は違反になる() {
    let 見本一覧 = [
        奪う宣言の見本 {
            見本の名前: "マクロの定義",
            原文: concat!("macro_rules! include_", "bytes {\n    () => {};\n}").to_string(),
        },
        奪う宣言の見本 {
            見本の名前: "別の場所から取り込む宣言",
            原文: concat!("use 別の場所::include_", "bytes;").to_string(),
        },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(ファイル1つを検査する(Path::new("crates/例/src/例.rs"), &見本.原文).len(), 1, "{}", 見本.見本の名前);
    }
}

#[test]
fn 差し込む場所と拡張子だけの雛形は特定のファイルを指さない() {
    let 見本一覧 = [
        ("差し込む場所と拡張子だけの雛形", r#"let 雛形 = "{}.json";"#, 0),
        ("差し込む場所を名前に持つ雛形", r#"let 雛形 = "songs/{名前}.json";"#, 0),
        ("特定のファイル", r#"let 語 = "shaders/scene.slang";"#, 1),
        ("名前の字が残る差し込みの雛形", r#"let 語 = "chunk_{}.json";"#, 1),
    ];
    let 失敗: Vec<&str> = 見本一覧.iter().filter(|(_, 原文, 期待する件数)| ファイル内の出現を集める(原文).len() != *期待する件数).map(|(名前, _, _)| *名前).collect();
    assert!(失敗.is_empty(), "特定のファイルを指すかの判定が食い違った: {失敗:?}");
}
