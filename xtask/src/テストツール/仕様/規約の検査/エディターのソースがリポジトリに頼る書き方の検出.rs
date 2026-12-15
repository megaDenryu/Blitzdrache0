//! エディターだけが使うクレートのソースが、実行時にリポジトリの中のファイルかビルドの出力先を読む書き方を違反として報告することを確かめる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断9」

use std::path::Path;

use crate::conform::エディターがリポジトリを読まないことの検査::リポジトリに頼る書き方の判定def::リポジトリに頼る書き方の判定;
use crate::conform::ソースごとの判定::原文から違反を見つける判定;

/// 見本の原文を書いたファイル。クレート `blitz_editor` のソースの直下にある。
const 見本のファイル: &str = "crates/blitz_editor/src/見本.rs";
/// 見本のクレートの `Cargo.toml` のあるフォルダー。
const 見本のクレートのフォルダー: &str = "crates/blitz_editor";

fn 違反の行番号を集める(原文: &str) -> Vec<usize> {
    let 判定 = リポジトリに頼る書き方の判定::fromリポジトリ直下の名前一覧(vec!["crates".to_string(), "assets".to_string()], Path::new(見本のクレートのフォルダー));
    let mut 行番号一覧: Vec<usize> = 判定.原文から違反の一覧を見つける(Path::new(見本のファイル), 原文).into_iter().filter_map(|違反| 違反.行番号).collect();
    行番号一覧.sort_unstable();
    行番号一覧
}

struct 書き方の見本 {
    名前: String,
    原文: String,
    期待する行番号: Vec<usize>,
}

impl 書き方の見本 {
    fn new(名前: &str, 原文: &str, 期待する行番号: &[usize]) -> Self {
        Self {
            名前: 名前.to_string(),
            原文: 原文.to_string(),
            期待する行番号: 期待する行番号.to_vec(),
        }
    }
}

fn 見本の違反の行番号を期待と比べる(見本一覧: Vec<書き方の見本>) {
    for 見本 in 見本一覧 {
        assert_eq!(違反の行番号を集める(&見本.原文), 見本.期待する行番号, "{}", 見本.名前);
    }
}

#[test]
fn エディターだけが使うクレートのソースは実行時にリポジトリの中のファイルかビルドの出力先を読む書き方を違反として報告する() {
    let mut 見本一覧 = vec![
        書き方の見本::new(
            "クレートの外へ出る include_bytes とパスを解けない include_str と include と current_dir でファイルを読む",
            "fn 甲() {\n    let 中身 = include_bytes!(\"../../x.bin\");\n    let 場所 = std::env::current_dir();\n    let 文 = include_str!(concat!(\"a\", \"b\"));\n    include!(甲);\n}\n",
            &[2, 2, 3, 4, 5],
        ),
        書き方の見本::new(
            "リポジトリ直下の名前で始まるパスの文字列と親へ上るパスの文字列を書く",
            "const 甲: &str = \"assets/a.bin\";\nconst 乙: &str = \"crates\\\\blitz_editor\";\nconst 丙: &str = \"../a\";\n",
            &[1, 2, 3],
        ),
        書き方の見本::new(
            "ドライブ文字とuncと home と users とチルダで始まる絶対パスの文字列を書く",
            "const 甲: &str = \"C:/devs/a\";\nconst 乙: &str = \"d:\\\\a\";\nconst 丙: &str = \"\\\\\\\\共有\\\\a\";\nconst 丁: &str = \"/home/利用者/a\";\nconst 戊: &str = \"/Users/利用者/a\";\nconst 己: &str = \"~/a\";\n",
            &[1, 2, 3, 4, 5, 6],
        ),
        書き方の見本::new("cargo の版の環境変数はビルドの出力先を指さないため違反にしない", "const 版: &str = env!(\"CARGO_PKG_VERSION\");\n", &[]),
    ];
    for 名前 in ["CARGO_MANIFEST_DIR", "CARGO_MANIFEST_PATH", "OUT_DIR", "CARGO_TARGET_DIR", "CARGO_TARGET_TMPDIR"] {
        見本一覧.push(書き方の見本::new(&format!("ビルドの出力先を指す環境変数 {名前} を env で読む"), &format!("const 甲: &str = env!(\"{名前}\");\n"), &[1]));
    }
    見本の違反の行番号を期待と比べる(見本一覧);
}

#[test]
fn エディターだけが使うクレートのソースは、クレートのフォルダーの中に収まる埋め込みを違反にせず、クレートの外へ出る埋め込みと解けない埋め込みを違反として報告する() {
    見本の違反の行番号を期待と比べる(vec![
        書き方の見本::new("クレートの中のファイルを include_str で埋め込む", "const 甲: &str = include_str!(\"記号の絵/a.svg\");\n", &[]),
        書き方の見本::new(
            "親へ上ってもクレートの中に収まるファイルは、親へ上る区切りの文字列として二重に数えない",
            "const 甲: &str = include_str!(\"../記号の絵/a.svg\");\n",
            &[],
        ),
        書き方の見本::new(
            "リポジトリ直下の名前で始まるパスでも、ファイルのフォルダーから解いてクレートの中に収まるなら違反にしない",
            "const 甲: &[u8] = include_bytes!(\"assets/a.bin\");\n",
            &[],
        ),
        書き方の見本::new("括弧の中に空白と改行を挟んでも、文字列リテラル1つならクレートの中の include を違反にしない", "include!(\n    \"部品/a.rs\"\n);\n", &[]),
        書き方の見本::new(
            "親へ上ってクレートの外へ出る埋め込みは、マクロと親へ上る区切りの文字列の2件を報告する",
            "const 甲: &str = include_str!(\"../../assets/a.txt\");\n",
            &[1, 1],
        ),
        書き方の見本::new("文字列リテラルの絶対パスの埋め込みは、解けないため違反にする", "const 甲: &str = include_str!(\"/etc/a.txt\");\n", &[1]),
        書き方の見本::new("ドライブ文字つきの埋め込みは、解けないためマクロとパスの2件を報告する", "const 甲: &str = include_str!(\"C:/a.txt\");\n", &[1, 1]),
        書き方の見本::new(
            "concat で組み立てた埋め込みは、引数が文字列リテラル1つでないため違反にする",
            "const 甲: &str = include_str!(concat!(env!(\"OUT_DIR\"), \"/a.txt\"));\n",
            &[1, 1],
        ),
        書き方の見本::new("マクロの変数を引数にした埋め込みは、パスを解けないため違反にする", "const 甲: &str = include_str!($絵のパス);\n", &[1]),
    ]);
}
