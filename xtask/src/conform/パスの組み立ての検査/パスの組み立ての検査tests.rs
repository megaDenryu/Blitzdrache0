//! パスの組み立ての検査が、文字列リテラルでパスを組み立てる書き方だけを見つけ、文字列の並びを繋ぐ `join` と、定数を渡す書き方と、末尾の試験のモジュールと、試験のファイルとディレクトリを数えないことを確かめる。

use std::path::Path;

use super::{findパスを組み立てる行, パスの組み立てを検査する};

#[test]
fn リテラルを渡すパスの組み立てを行ごとに見つける() {
    let 原文 = "let a = Path::new(\"assets\");\nlet b = PathBuf::from(\"target\").join(\"x.log\");\nlet c = 置き場.join(format!(\"{名前}.txt\"));\nconst D: &str = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets\");\n";
    assert_eq!(findパスを組み立てる行(原文), vec![1, 2, 2, 3, 4]);
}

#[test]
fn 文字列の並びを繋ぐjoinと定数を渡す書き方とコメントは数えない() {
    let 原文 = "let a = 一覧.join(\", \");\nlet b = 一覧.join(\"/\");\nlet c = 置き場.join(名前);\n// Path::new(\"assets\")\nlet d = 一覧.join(\"\\n\");\nlet e = 一覧.join(\"と\");\n";
    assert!(findパスを組み立てる行(原文).is_empty());
}

#[test]
fn 試験のモジュールは数えず試験のファイルを指す宣言の後は数える() {
    let 原文 = "#[cfg(test)]\nmod 別の試験;\nlet a = Path::new(\"assets\");\n#[cfg(test)]\nmod tests {\n    let b = Path::new(\"x\");\n}\n";
    assert_eq!(findパスを組み立てる行(原文), vec![3]);
}

#[test]
fn 試験だけの関数の中は数えず閉じた後は数える() {
    let 原文 = "#[cfg(test)]\nfn 試験だけ() -> P {\n    PathBuf::from(\"x\")\n}\nlet a = Path::new(\"assets\");\nlet b = 一覧.join(\"x\");\n";
    assert_eq!(findパスを組み立てる行(原文), vec![5]);
}

#[test]
fn 改名した後の試験のファイルとディレクトリは見ない() {
    let 原文 = "let a = Path::new(\"assets\");\n";
    for パス in ["crates/foo/src/建物tests.rs", "crates/foo/src/建物test準備.rs", "crates/foo/src/建物tests/x.rs", "crates/foo/src/建物_tests/x.rs"] {
        assert!(パスの組み立てを検査する(Path::new(パス), 原文).is_empty(), "{パス}");
    }
}

// 反証: 型の定義のファイルと、英語の語の末尾が`tests`になるだけの名前まで試験とみなすと、本番のパスの組み立てを見落とす。
#[test]
fn 試験でない名前のファイルとディレクトリは見る() {
    let 原文 = "let a = Path::new(\"assets\");\n";
    for パス in ["crates/foo/src/建物def.rs", "crates/foo/src/contests.rs", "crates/foo/src/contests/x.rs"] {
        assert_eq!(パスの組み立てを検査する(Path::new(パス), 原文).len(), 1, "{パス}");
    }
}
