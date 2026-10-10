use std::error::Error;
use std::path::Path;

use super::super::cargo_toml_parse::パッケージ宣言のファイル名;
use super::super::リポジトリの中のソースの読み手の定義::リポジトリの中のソースの読み手;
use super::{クレート依存の一覧, クレート名};
use crate::リポジトリのパス::リポジトリの中の木を組み立てる;
use crate::試験の一時ディレクトリの定義::試験の一時ディレクトリ;
use blitz_file::相対ファイルパス;

fn 宣言を足す(一覧: &mut クレート依存の一覧, 名前: &str, 依存節: &str) {
    一覧.宣言を足す(&Path::new(名前).join(パッケージ宣言のファイル名), &format!("[package]\nname = \"{名前}\"\n{依存節}"));
}

#[test]
fn クレート名が重複した宣言を違反と件数に載せる() {
    let mut 一覧 = クレート依存の一覧::new();
    宣言を足す(&mut 一覧, "same", "");
    let 二つ目 = Path::new("other").join(パッケージ宣言のファイル名);
    一覧.宣言を足す(&二つ目, "[package]\nname = \"same\"\n");
    assert_eq!(一覧.宣言の件数(), 2);
    assert_eq!(一覧.宣言のパス(&クレート名::from宣言の名前("same")), Some(Path::new("same/Cargo.toml")));
    let 違反 = 一覧.解析の違反一覧();
    assert_eq!(違反.len(), 1);
    assert_eq!(違反[0].パス, 二つ目);
    assert!(違反[0].説明.contains("クレート名が重複している: same"));
}

#[test]
fn 置き場所を求められない宣言のパスを解析違反にする() {
    let mut 一覧 = クレート依存の一覧::new();
    一覧.宣言を足す(Path::new(""), "[package]\nname = \"invalid_path\"\n");
    assert_eq!(一覧.宣言の件数(), 1);
    assert!(一覧.宣言のパス(&クレート名::from宣言の名前("invalid_path")).is_none());
    let 違反 = 一覧.解析の違反一覧();
    assert_eq!(違反.len(), 1);
    assert!(違反[0].説明.contains("置き場所を求められない"));
}

#[test]
fn 宣言を読めない入力を違反と件数に載せ残りも読む() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::try_new()?;
    let 読めない = 一時.ディレクトリ().相対ファイルパスを繋ぐ(&相対ファイルパス::try_from斜線で区切った表記(&format!("missing/{パッケージ宣言のファイル名}"))?);
    let 読める = 一時.ディレクトリ().相対ファイルパスを繋ぐ(&相対ファイルパス::try_from斜線で区切った表記(パッケージ宣言のファイル名)?);
    読める.try_一時ファイル経由で書き込む(
        b"[package]
name = \"readable\"
",
    )?;
    let リポジトリ = リポジトリの中の木を組み立てる();
    let 読み手 = リポジトリの中のソースの読み手::new(&リポジトリ);
    let 一覧 = クレート依存の一覧::from宣言の一覧(&読み手, vec![読めない.clone(), 読める.clone()]);
    assert_eq!(一覧.宣言の件数(), 2);
    assert_eq!(一覧.宣言のパス(&クレート名::from宣言の名前("readable")), Some(読み手.表記(&読める).as_path()));
    let 違反 = 一覧.解析の違反一覧();
    assert_eq!(違反.len(), 1);
    assert_eq!(違反[0].パス, 読み手.表記(&読めない));
    assert!(違反[0].説明.contains("パッケージ宣言を読めない"));
    Ok(())
}

#[test]
fn 辿れるクレートは循環を止め開発用と組み立て用と外部依存を外す() {
    let mut 一覧 = クレート依存の一覧::new();
    宣言を足す(
        &mut 一覧,
        "start",
        "[dependencies]\nmiddle = \"1\"\nexternal = \"1\"\n[dev-dependencies]\ndev_only = \"1\"\n[build-dependencies]\nbuild_only = \"1\"\n",
    );
    宣言を足す(&mut 一覧, "middle", "[dependencies]\nstart = \"1\"\n[target.'cfg(windows)'.dependencies]\nleaf = { version = \"1\", optional = true }\n");
    for 名前 in ["dev_only", "build_only", "leaf", "unrelated"] {
        宣言を足す(&mut 一覧, 名前, "");
    }
    let 起点 = クレート名::from宣言の名前("start");
    let 名前一覧: Vec<String> = 一覧.辿れるクレートを集める(&起点).iter().map(ToString::to_string).collect();
    assert_eq!(名前一覧, vec!["leaf", "middle", "start"]);
    assert!(一覧.辿れるクレートを集める(&クレート名::from宣言の名前("missing")).is_empty());
    assert!(一覧.起点から辿る(&起点).find終点までの経路(&クレート名::from宣言の名前("dev_only")).is_none());
    assert!(一覧.起点から辿る(&起点).find終点までの経路(&クレート名::from宣言の名前("unrelated")).is_none());
    let 経路 = 一覧
        .起点から辿る(&起点)
        .find終点までの経路(&クレート名::from宣言の名前("leaf"))
        .map(|経路| 経路.iter().map(ToString::to_string).collect::<Vec<_>>());
    assert_eq!(経路, Some(vec!["start".to_string(), "middle".to_string(), "leaf".to_string()]));
}
