//! この試験は、エディターだけが使うクレートの集め方と、検査するものが無いときに素通りさせない契約を確かめる。

use std::error::Error;

use std::path::Path;

use super::super::cargo_toml_parse::パッケージ宣言のファイル名;
use super::super::dependency_whitelist;
use super::super::クレート依存の一覧の定義::{クレート依存の一覧, クレート名};
use super::super::ソースごとの判定::集めたソース;
use super::検査するエディターのクレートの定義::検査するエディターのクレート;
use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;

use super::super::クレート依存の一覧の定義::試験の一時ディレクトリの定義::試験の一時ディレクトリ;

fn 集める(作る: fn(&Path) -> std::io::Result<()>) -> Result<集めたソース, Box<dyn Error>> {
    let ディレクトリ = 試験の一時ディレクトリ::作る()?;
    作る(ディレクトリ.パス())?;
    let 名前 = クレート名::宣言の名前から作る("test_editor");
    Ok(検査するエディターのクレート::置き場所を指して作る(名前, ディレクトリ.パス().to_path_buf()).ソースを集める()?)
}

fn 宣言を書く(場所: &Path) -> std::io::Result<()> {
    std::fs::write(場所.join(パッケージ宣言のファイル名), "[package]\nname = \"test_editor\"\n")
}

fn 宣言とソースを書く(場所: &Path) -> std::io::Result<()> {
    宣言を書く(場所)?;
    std::fs::create_dir_all(場所.join("src"))?;
    std::fs::write(場所.join("src").join("main.rs"), "fn main() {}\n")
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
    let mut 名前一覧: Vec<String> = 検査するエディターのクレート::エディターだけが使うものを集める(一覧).iter().map(|クレート| クレート.クレート名().to_string()).collect();
    名前一覧.sort();
    名前一覧
}

#[test]
fn エディターから辿れてゲームから辿れないクレートだけを集める() {
    let エディター = エディターの実行ファイルのクレート::クレート名().to_string();
    let ゲーム = dependency_whitelist::ゲームの実行ファイルのクレート名();
    let mut 一覧 = クレート依存の一覧::生成する();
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
    assert_eq!(集めた名前(&クレート依存の一覧::生成する()), vec![エディターの実行ファイルのクレート::クレート名().to_string()]);
}
