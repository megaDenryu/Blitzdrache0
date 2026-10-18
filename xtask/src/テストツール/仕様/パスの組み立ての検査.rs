//! パスの組み立ての検査が、パスの宣言の外で文字列リテラルからパスを組み立てる書き方を違反として報告することを確かめる。
//! 参照: CLAUDE.md「パスの宣言」と「機械的強制」(文字列リテラルでパスを組み立てる書き方が `blitz_file` と試験の外に無いこと)

use std::path::Path;

use crate::conform::パスの組み立ての検査::{findパスを組み立てる行, パスの組み立てを検査する};

#[test]
fn path_new_と_pathbuf_from_と_join_のどれかへ文字列リテラルを渡す書き方と_concat_で_cargo_manifest_dir_からパスを作る書き方をパスの宣言の外の違反として行ごとに報告する() {
    let 原文 = "let a = Path::new(\"assets\");\nlet b = PathBuf::from(\"target\").join(\"x.log\");\nlet c = 置き場.join(format!(\"{名前}.txt\"));\nconst D: &str = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets\");\n";
    assert_eq!(findパスを組み立てる行(原文), vec![1, 2, 2, 3, 4]);
}

#[test]
fn cfg_test_を付けた波括弧の中のパスの組み立ては数えず試験のファイルを指す_mod_宣言だけの_cfg_test_の後に書かれた本番のパスの組み立ては数える() {
    let 原文 = "#[cfg(test)]\nmod 別の試験;\nlet a = Path::new(\"assets\");\n#[cfg(test)]\nmod tests {\n    let b = Path::new(\"x\");\n}\n";
    assert_eq!(findパスを組み立てる行(原文), vec![3]);
}

// 反証: 型の定義のファイルと、英語の語の末尾が`tests`になるだけの名前まで試験とみなすと、本番のパスの組み立てを見落とす。
#[test]
fn 末尾が_def_のファイルと英語の語の末尾が_tests_になるだけの名前のファイルを試験のファイルとみなさずパスの組み立てを数える() {
    let 原文 = "let a = Path::new(\"assets\");\n";
    for パス in ["crates/foo/src/建物def.rs", "crates/foo/src/contests.rs", "crates/foo/src/contests/x.rs"] {
        assert_eq!(パスの組み立てを検査する(Path::new(パス), 原文).len(), 1, "{パス}");
    }
}
