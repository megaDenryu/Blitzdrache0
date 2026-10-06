//! リポジトリに頼る書き方の判定の試験。4つの書き方を見つけることと、コメントの中の語・リポジトリと関係の無い文字列・名前の途中で一致するだけの文字列を見つけないことを確かめる。

use std::path::Path;

use super::リポジトリに頼る書き方の判定の定義::リポジトリに頼る書き方の判定;

fn 違反の行番号を集める(原文: &str) -> Vec<usize> {
    let 判定 = リポジトリに頼る書き方の判定::最上位の名前一覧から作る(vec!["crates".to_string(), "assets".to_string()]);
    判定.原文から違反の一覧を見つける(Path::new("試験.rs"), 原文).into_iter().filter_map(|違反| 違反.行番号).collect()
}

#[test]
fn 埋め込むマクロと作業ディレクトリを読む関数を行ごとに見つける() {
    let 原文 = "fn 甲() {\n    let 中身 = include_bytes!(\"x.bin\");\n    let 場所 = std::env::current_dir();\n}\n";
    assert_eq!(違反の行番号を集める(原文), vec![2, 3]);
}

#[test]
fn ビルド時のパスの環境変数の名前を見つける() {
    assert_eq!(違反の行番号を集める("const 甲: &str = env!(\"CARGO_MANIFEST_DIR\");\n"), vec![1]);
    assert_eq!(違反の行番号を集める("const 版: &str = env!(\"CARGO_PKG_VERSION\");\n"), Vec::<usize>::new());
}

#[test]
fn 最上位の名前で始まるパスと親へ上るパスを見つける() {
    assert_eq!(違反の行番号を集める("const 甲: &str = \"assets/a.bin\";\nconst 乙: &str = \"crates\\\\blitz_editor\";\nconst 丙: &str = \"../a\";\n"), vec![1, 2, 3]);
}

#[test]
fn 名前の途中で一致するだけの文字列と関係の無い文字列は見つけない() {
    assert_eq!(
        違反の行番号を集める("const 甲: &str = \"assetsの一覧\";\nconst 乙: &str = \"Blitzdrache0 エディター\";\nconst 丙: &str = \"a..b\";\n"),
        Vec::<usize>::new()
    );
}

#[test]
fn コメントの中の語は見つけない() {
    assert_eq!(違反の行番号を集める("// include_bytes! と current_dir と \"assets/a\" は使わない\nfn 甲() {}\n"), Vec::<usize>::new());
}
