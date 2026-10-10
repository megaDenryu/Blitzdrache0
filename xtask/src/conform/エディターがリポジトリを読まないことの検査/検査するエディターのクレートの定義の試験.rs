//! この試験は、エディターだけが使うクレートの集め方と、検査するものが無いときに素通りさせない契約を確かめる。

use std::error::Error;

use std::path::Path;

use super::super::cargo_toml_parse::パッケージ宣言のファイル名;
use super::super::dependency_whitelist;
use super::super::クレート依存の一覧の定義::{クレート依存の一覧, クレート名};
use super::super::ソースごとの判定::集めたソース;
use super::super::リポジトリの中のソースの読み手の定義::リポジトリの中のソースの読み手;
use super::検査するエディターのクレートの定義::検査するエディターのクレート;
use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;
use crate::リポジトリのパス::パッケージのパス;
use crate::リポジトリのパス::リポジトリの中の木を組み立てる;
use crate::試験の一時ディレクトリの定義::試験の一時ディレクトリ;
use blitz_file::相対ファイルパス;

fn 集める(作る: fn(&パッケージのパス) -> Result<(), Box<dyn Error>>) -> Result<集めたソース, Box<dyn Error>> {
    let ディレクトリ = 試験の一時ディレクトリ::try_new()?;
    作る(&パッケージのパス::ルートから組み立てる(ディレクトリ.ディレクトリ().clone()))?;
    let 名前 = クレート名::from宣言の名前("test_editor");
    let リポジトリ = リポジトリの中の木を組み立てる();
    Ok(検査するエディターのクレート::fromクレート名と置き場所(名前, ディレクトリ.ディレクトリ().clone()).try_ソースを集める(&リポジトリの中のソースの読み手::new(&リポジトリ))?)
}

fn 宣言を書く(パッケージ: &パッケージのパス) -> Result<(), Box<dyn Error>> {
    Ok(パッケージ.パッケージ宣言().try_一時ファイル経由で書き込む(
        b"[package]
name = \"test_editor\"
",
    )?)
}

fn 宣言とソースを書く(パッケージ: &パッケージのパス) -> Result<(), Box<dyn Error>> {
    宣言を書く(パッケージ)?;
    let ファイル = パッケージ.ソース().このディレクトリ().相対ファイルパスを繋ぐ(&相対ファイルパス::try_from斜線で区切った表記("main.rs")?);
    Ok(ファイル.try_親のディレクトリを作って一時ファイル経由で書き込む(
        b"fn main() {}
",
    )?)
}

#[test]
fn クレートの宣言が無ければ素通りさせずに判定できないとする() -> Result<(), Box<dyn Error>> {
    let 集めた = 集める(|_| Ok(()))?;
    assert!(matches!(集めた, 集めたソース::判定できない(違反) if 違反.パス.ends_with(パッケージ宣言のファイル名)));
    Ok(())
}

#[test]
fn ソースが1つも無ければ素通りさせずに判定できないとする() -> Result<(), Box<dyn Error>> {
    let 集めた = 集める(宣言を書く)?;
    assert!(matches!(集めた, 集めたソース::判定できない(違反) if 違反.パス.ends_with("src")));
    Ok(())
}

#[test]
fn 宣言とソースがあればソースを集める() -> Result<(), Box<dyn Error>> {
    let 集めた = 集める(宣言とソースを書く)?;
    assert!(matches!(集めた, 集めたソース::判定できる { ファイル一覧, .. } if ファイル一覧.len() == 1));
    Ok(())
}

fn 宣言を足す(一覧: &mut クレート依存の一覧, 名前: &str, 依存一覧: &[&str]) {
    let 依存節: String = 依存一覧.iter().map(|依存| format!("{依存} = {{ path = \"../{依存}\" }}\n")).collect();
    let パス = Path::new("crates").join(名前).join(パッケージ宣言のファイル名);
    一覧.宣言を足す(&パス, &format!("[package]\nname = \"{名前}\"\n[dependencies]\n{依存節}"));
}

fn 集めた名前(一覧: &クレート依存の一覧) -> Vec<String> {
    let リポジトリ = リポジトリの中の木を組み立てる();
    let 読み手 = リポジトリの中のソースの読み手::new(&リポジトリ);
    let mut 名前一覧: Vec<String> = match 検査するエディターのクレート::try_エディターだけが使うものを集める(&読み手, 一覧) {
        Ok(集めた) => 集めた,
        Err(破れ) => panic!("試験の宣言から置き場所を求められない: {破れ}"),
    }
    .iter()
    .map(|クレート| クレート.クレート名().to_string())
    .collect();
    名前一覧.sort();
    名前一覧
}

#[test]
fn エディターから辿れてゲームから辿れないクレートだけを集める() {
    let エディター = エディターの実行ファイルのクレート::クレート名().to_string();
    let ゲーム = dependency_whitelist::ゲームの実行ファイルのクレート名();
    let mut 一覧 = クレート依存の一覧::new();
    宣言を足す(&mut 一覧, &エディター, &["moved_view", "shared_render"]);
    宣言を足す(&mut 一覧, "moved_view", &["moved_view_parts", "shared_render"]);
    宣言を足す(&mut 一覧, "moved_view_parts", &[]);
    宣言を足す(&mut 一覧, "shared_render", &[]);
    宣言を足す(&mut 一覧, ゲーム, &["shared_render"]);
    let mut 期待 = vec![エディター, "moved_view".to_string(), "moved_view_parts".to_string()];
    期待.sort();
    assert_eq!(集めた名前(&一覧), 期待);
}

#[test]
fn エディターの宣言が無ければエディターのクレートを名指しで返す() {
    assert_eq!(集めた名前(&クレート依存の一覧::new()), vec![エディターの実行ファイルのクレート::クレート名().to_string()]);
}
