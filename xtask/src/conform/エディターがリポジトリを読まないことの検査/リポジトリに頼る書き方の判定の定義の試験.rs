//! リポジトリに頼る書き方の判定の試験。5つの書き方を見つけることと、コメントの中の語・リポジトリと関係の無い文字列・名前の途中で一致するだけの文字列を見つけないことを確かめる。
//! 埋め込むマクロ3種とビルド時のパスの環境変数5種は、判定の表を写さずに試験の側で1つずつ名指す。表から1つ消したときに試験が落ちるようにするためである。

use std::path::Path;

use super::super::ソースごとの判定::原文から違反を見つける判定;
use super::リポジトリに頼る書き方の判定の定義::リポジトリに頼る書き方の判定;

fn 違反の行番号を集める(原文: &str) -> Vec<usize> {
    let 判定 = リポジトリに頼る書き方の判定::from最上位の名前一覧(vec!["crates".to_string(), "assets".to_string()]);
    let mut 行番号一覧: Vec<usize> = 判定.原文から違反の一覧を見つける(Path::new("試験.rs"), 原文).into_iter().filter_map(|違反| 違反.行番号).collect();
    行番号一覧.sort_unstable();
    行番号一覧
}

#[test]
fn 埋め込むマクロ3種と作業ディレクトリを読む関数を行ごとに見つける() {
    let 原文 = "fn 甲() {\n    let 中身 = include_bytes!(\"x.bin\");\n    let 場所 = std::env::current_dir();\n    let 文 = include_str!(\"x.txt\");\n    include!(\"x.rs\");\n}\n";
    assert_eq!(違反の行番号を集める(原文), vec![2, 3, 4, 5]);
}

#[test]
fn ビルド時のパスの環境変数5種の名前を見つける() {
    for 名前 in ["CARGO_MANIFEST_DIR", "CARGO_MANIFEST_PATH", "OUT_DIR", "CARGO_TARGET_DIR", "CARGO_TARGET_TMPDIR"] {
        assert_eq!(違反の行番号を集める(&format!("const 甲: &str = env!(\"{名前}\");\n")), vec![1], "{名前}");
    }
    assert_eq!(違反の行番号を集める("const 版: &str = env!(\"CARGO_PKG_VERSION\");\n"), Vec::<usize>::new());
}

#[test]
fn 最上位の名前で始まるパスと親へ上るパスを見つける() {
    assert_eq!(違反の行番号を集める("const 甲: &str = \"assets/a.bin\";\nconst 乙: &str = \"crates\\\\blitz_editor\";\nconst 丙: &str = \"../a\";\n"), vec![1, 2, 3]);
}

#[test]
fn 作業ディレクトリを起点にして最上位の名前で始まるパスを見つける() {
    assert_eq!(
        違反の行番号を集める("const 甲: &str = \"./assets/a.bin\";\nconst 乙: &str = \".\\\\crates\\\\a\";\nconst 丙: &str = \"././assets\";\n"),
        vec![1, 2, 3]
    );
    assert_eq!(違反の行番号を集める("const 甲: &str = \"./設定.json\";\n"), Vec::<usize>::new());
}

#[test]
fn 開発機の絶対パスを見つける() {
    let 原文 = "const 甲: &str = \"C:/devs/a\";\nconst 乙: &str = \"d:\\\\a\";\nconst 丙: &str = \"\\\\\\\\共有\\\\a\";\nconst 丁: &str = \"/home/利用者/a\";\nconst 戊: &str = \"/Users/利用者/a\";\nconst 己: &str = \"~/a\";\n";
    assert_eq!(違反の行番号を集める(原文), vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn 名前の途中で一致するだけの文字列と関係の無い文字列は見つけない() {
    assert_eq!(
        違反の行番号を集める("const 甲: &str = \"assetsの一覧\";\nconst 乙: &str = \"Blitzdrache0 エディター\";\nconst 丙: &str = \"a..b\";\nconst 丁: &str = \"幅: 3/4\";\n"),
        Vec::<usize>::new()
    );
}

#[test]
fn コメントの中の語は見つけない() {
    assert_eq!(違反の行番号を集める("// include_bytes! と current_dir と \"assets/a\" は使わない\nfn 甲() {}\n"), Vec::<usize>::new());
}
