//! @contract @see パスの組み立ての検査が、パスの宣言の外で文字列リテラルからパスを組み立てる書き方を違反として報告することを確かめる。
//! 参照: `.claude/規約/コード/依存とパス.md` の「パスの宣言」と `.claude/規約/検査とコード健康診断.md` の「機械的強制」(文字列リテラルでパスを組み立てる書き方が `blitz_file` とテストの外に無いこと)

use std::path::Path;

use crate::conform::パスの組み立ての検査::{findパスを組み立てる行, パスの組み立てを検査する};

#[test]
fn path_newとpathbuf_fromとjoinのどれかへ文字列リテラルを渡す書き方とconcatでcargo_manifest_dirからパスを作る書き方をパスの宣言の外の違反として行ごとに報告する() {
    let 原文 = "let a = Path::new(\"assets\");\nlet b = PathBuf::from(\"target\").join(\"x.log\");\nlet c = フォルダー.join(format!(\"{名前}.txt\"));\nconst D: &str = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets\");\n";
    assert_eq!(findパスを組み立てる行(原文), vec![1, 2, 2, 3, 4]);
}

#[test]
fn cfg_testを付けた波括弧の中のパスの組み立ては数えずテストのファイルを指すmod宣言だけのcfg_testの後に書かれた本番のパスの組み立ては数える() {
    let 原文 = "#[cfg(test)]\nmod 別のテスト;\nlet a = Path::new(\"assets\");\n#[cfg(test)]\nmod tests {\n    let b = Path::new(\"x\");\n}\n";
    assert_eq!(findパスを組み立てる行(原文), vec![3]);
}

struct ファイル名の見本 {
    名前: &'static str,
    パス: &'static str,
}

#[test]
fn 末尾がdefのファイルと英語の語の末尾がtestsになるだけの名前のファイルをテストのファイルとみなさずパスの組み立てを数える() {
    let 原文 = "let a = Path::new(\"assets\");\n";
    let 見本一覧 = [
        ファイル名の見本 {
            名前: "型の定義のファイル",
            パス: "crates/foo/src/建物def.rs",
        },
        ファイル名の見本 {
            名前: "英語の語の末尾がtestsになるだけのファイル",
            パス: "crates/foo/src/contests.rs",
        },
        ファイル名の見本 {
            名前: "英語の語の末尾がtestsになるだけのディレクトリの下のファイル",
            パス: "crates/foo/src/contests/x.rs",
        },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(パスの組み立てを検査する(Path::new(見本.パス), 原文).len(), 1, "{}: {}", 見本.名前, 見本.パス);
    }
}
