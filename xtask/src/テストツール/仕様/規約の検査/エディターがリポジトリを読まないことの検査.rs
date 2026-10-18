//! エディターだけが使うクレートのソースが、実行時にリポジトリの中のファイルかビルドの出力先を読む書き方を違反として報告し、検査するものが無いことを違反0件と読ませないことを確かめる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断9」

use std::error::Error;
use std::path::Path;

use blitz_file::{ディレクトリ名, 相対ディレクトリパス};

use crate::conform::エディターがリポジトリを読まないことの検査::try_エディターのソースを検査する;
use crate::conform::エディターがリポジトリを読まないことの検査::リポジトリに頼る書き方の判定def::リポジトリに頼る書き方の判定;
use crate::conform::ソースごとの判定::原文から違反を見つける判定;
use crate::conform::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;
use crate::テストの一時ディレクトリdef::テストの一時ディレクトリ;
use crate::リポジトリのパス::{パッケージのパス, リポジトリの中のパス};

fn 違反の行番号を集める(原文: &str) -> Vec<usize> {
    let 判定 = リポジトリに頼る書き方の判定::from最上位の名前一覧(vec!["crates".to_string(), "assets".to_string()]);
    let mut 行番号一覧: Vec<usize> = 判定.原文から違反の一覧を見つける(Path::new("見本.rs"), 原文).into_iter().filter_map(|違反| 違反.行番号).collect();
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

#[test]
fn エディターだけが使うクレートのソースは実行時にリポジトリの中のファイルかビルドの出力先を読む書き方を違反として報告する() {
    let mut 見本一覧 = vec![
        書き方の見本::new(
            "include_str と include_bytes と include と current_dir でファイルを読む",
            "fn 甲() {\n    let 中身 = include_bytes!(\"x.bin\");\n    let 場所 = std::env::current_dir();\n    let 文 = include_str!(\"x.txt\");\n    include!(\"x.rs\");\n}\n",
            &[2, 3, 4, 5],
        ),
        書き方の見本::new(
            "リポジトリの最上位の名前で始まるパスの文字列と親へ上るパスの文字列を書く",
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
    for 見本 in 見本一覧 {
        assert_eq!(違反の行番号を集める(&見本.原文), 見本.期待する行番号, "{}", 見本.名前);
    }
}

struct 検査するものが無い見本 {
    名前: &'static str,
    木を準備する: fn(&リポジトリの中のパス) -> Result<(), Box<dyn Error>>,
    期待する説明の一部: &'static str,
}

fn エディターのクレートのディレクトリ名() -> Result<ディレクトリ名, Box<dyn Error>> {
    Ok(ディレクトリ名::try_new(エディターの実行ファイルのクレート::クレート名().to_string())?)
}

fn クレート置き場だけを作る(リポジトリ: &リポジトリの中のパス) -> Result<(), Box<dyn Error>> {
    Ok(リポジトリ.クレート置き場().このディレクトリ().try_ディレクトリを作る()?)
}

fn エディターのクレートの宣言だけを書く(リポジトリ: &リポジトリの中のパス) -> Result<(), Box<dyn Error>> {
    let 置き場所 = リポジトリ
        .クレート置き場()
        .このディレクトリ()
        .相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(エディターのクレートのディレクトリ名()?));
    let 宣言 = format!("[package]\nname = \"{}\"\n", エディターの実行ファイルのクレート::クレート名());
    Ok(パッケージのパス::ルートから組み立てる(置き場所).パッケージ宣言().try_親のディレクトリを作って一時ファイル経由で書き込む(宣言.as_bytes())?)
}

fn 木を検査して違反の説明を集める(木を準備する: fn(&リポジトリの中のパス) -> Result<(), Box<dyn Error>>) -> Result<Vec<String>, Box<dyn Error>> {
    let 一時 = テストの一時ディレクトリ::try_new()?;
    let リポジトリ = リポジトリの中のパス::ルートから組み立てる(一時.ディレクトリ().clone());
    木を準備する(&リポジトリ)?;
    let 報告 = try_エディターのソースを検査する(&リポジトリの中のソースの読み手::new(&リポジトリ))?;
    Ok(報告.違反一覧().iter().map(|違反| 違反.説明.to_string()).collect())
}

#[test]
fn エディターだけが使うクレートの宣言かソースが無いとき検査するものが無いことを違反0件と読ませず違反にする() -> Result<(), Box<dyn Error>> {
    let 見本一覧 = [
        検査するものが無い見本 {
            名前: "クレートの宣言が無い",
            木を準備する: クレート置き場だけを作る,
            期待する説明の一部: "が無い。判断9",
        },
        検査するものが無い見本 {
            名前: "ソースが1つも無い",
            木を準備する: エディターのクレートの宣言だけを書く,
            期待する説明の一部: "ソースが1つも無い",
        },
    ];
    for 見本 in 見本一覧 {
        let 説明一覧 = 木を検査して違反の説明を集める(見本.木を準備する)?;
        assert!(説明一覧.iter().any(|説明| 説明.contains(見本.期待する説明の一部)), "{}: 違反の説明に「{}」が無い: {説明一覧:?}", 見本.名前, 見本.期待する説明の一部);
    }
    Ok(())
}
