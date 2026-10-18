//! エディターだけが使うクレートのソースが、実行時にリポジトリの中のファイルかビルドの出力先を読む書き方を違反として報告することを確かめる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断9」

use std::path::Path;

use crate::conform::エディターがリポジトリを読まないことの検査::リポジトリに頼る書き方の判定def::リポジトリに頼る書き方の判定;
use crate::conform::ソースごとの判定::原文から違反を見つける判定;

fn 違反の行番号を集める(原文: &str) -> Vec<usize> {
    let 判定 = リポジトリに頼る書き方の判定::from最上位の名前一覧(vec!["crates".to_string(), "assets".to_string()]);
    let mut 行番号一覧: Vec<usize> = 判定.原文から違反の一覧を見つける(Path::new("試験.rs"), 原文).into_iter().filter_map(|違反| 違反.行番号).collect();
    行番号一覧.sort_unstable();
    行番号一覧
}

#[test]
fn エディターだけが使うクレートのソースが_include_str_と_include_bytes_と_include_と_current_dir_でファイルを読む書き方を違反として報告する() {
    let 原文 = "fn 甲() {\n    let 中身 = include_bytes!(\"x.bin\");\n    let 場所 = std::env::current_dir();\n    let 文 = include_str!(\"x.txt\");\n    include!(\"x.rs\");\n}\n";
    assert_eq!(違反の行番号を集める(原文), vec![2, 3, 4, 5]);
}

#[test]
fn エディターだけが使うクレートのソースがビルドの出力先を指す環境変数を_env_で読む書き方を違反として報告し_cargo_pkg_version_は違反にしない() {
    for 名前 in ["CARGO_MANIFEST_DIR", "CARGO_MANIFEST_PATH", "OUT_DIR", "CARGO_TARGET_DIR", "CARGO_TARGET_TMPDIR"] {
        assert_eq!(違反の行番号を集める(&format!("const 甲: &str = env!(\"{名前}\");\n")), vec![1], "{名前}");
    }
    assert_eq!(違反の行番号を集める("const 版: &str = env!(\"CARGO_PKG_VERSION\");\n"), Vec::<usize>::new());
}

#[test]
fn エディターだけが使うクレートのソースがリポジトリの最上位の名前で始まるパスの文字列や親へ上るパスの文字列を書く書き方を違反として報告する() {
    assert_eq!(違反の行番号を集める("const 甲: &str = \"assets/a.bin\";\nconst 乙: &str = \"crates\\blitz_editor\";\nconst 丙: &str = \"../a\";\n"), vec![1, 2, 3]);
}

#[test]
fn エディターだけが使うクレートのソースがドライブ文字とuncと_home_と_users_と_チルダで始まる絶対パスの文字列を書く書き方を違反として報告する() {
    let 原文 = "const 甲: &str = \"C:/devs/a\";\nconst 乙: &str = \"d:\\a\";\nconst 丙: &str = \"\\\\共有\\a\";\nconst 丁: &str = \"/home/利用者/a\";\nconst 戊: &str = \"/Users/利用者/a\";\nconst 己: &str = \"~/a\";\n";
    assert_eq!(違反の行番号を集める(原文), vec![1, 2, 3, 4, 5, 6]);
}
