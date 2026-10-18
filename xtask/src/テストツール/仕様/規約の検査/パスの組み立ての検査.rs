//! パスの組み立ての検査が、パスの宣言の外で文字列リテラルからパスを組み立てる書き方を違反として報告することを確かめる。
//! 参照: CLAUDE.md「パスの宣言」と「機械的強制」(文字列リテラルでパスを組み立てる書き方が `blitz_file` とテストの外に無いこと)

use std::path::Path;

use crate::conform::パスの組み立ての検査::{findパスを組み立てる行, パスの組み立てを検査する};

#[test]
fn path_new_と_pathbuf_from_と_join_のどれかへ文字列リテラルを渡す書き方と_concat_で_cargo_manifest_dir_からパスを作る書き方をパスの宣言の外の違反として行ごとに報告する() {
    let 原文 = "let a = Path::new(\"assets\");\nlet b = PathBuf::from(\"target\").join(\"x.log\");\nlet c = 置き場.join(format!(\"{名前}.txt\"));\nconst D: &str = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets\");\n";
    assert_eq!(findパスを組み立てる行(原文), vec![1, 2, 2, 3, 4]);
}

#[test]
fn cfg_test_を付けた波括弧の中のパスの組み立ては数えずテストのファイルを指す_mod_宣言だけの_cfg_test_の後に書かれた本番のパスの組み立ては数える() {
    let 原文 = "#[cfg(test)]\nmod 別のテスト;\nlet a = Path::new(\"assets\");\n#[cfg(test)]\nmod tests {\n    let b = Path::new(\"x\");\n}\n";
    assert_eq!(findパスを組み立てる行(原文), vec![3]);
}

struct ファイル名の見本 {
    名前: &'static str,
    パス: &'static str,
}

#[test]
fn 末尾が_def_のファイルと英語の語の末尾が_tests_になるだけの名前のファイルをテストのファイルとみなさずパスの組み立てを数える() {
    let 原文 = "let a = Path::new(\"assets\");\n";
    let 見本一覧 = [
        ファイル名の見本 { 名前: "型の定義のファイル", パス: "crates/foo/src/建物def.rs" },
        ファイル名の見本 { 名前: "英語の語の末尾がtestsになるだけのファイル", パス: "crates/foo/src/contests.rs" },
        ファイル名の見本 { 名前: "英語の語の末尾がtestsになるだけのディレクトリの下のファイル", パス: "crates/foo/src/contests/x.rs" },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(パスの組み立てを検査する(Path::new(見本.パス), 原文).len(), 1, "{}: {}", 見本.名前, 見本.パス);
    }
}
