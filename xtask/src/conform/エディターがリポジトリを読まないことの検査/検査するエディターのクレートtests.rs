//! このテストは、エディターだけが使うクレートの集め方を確かめる。

use std::path::Path;

use super::super::cargo設定ファイルの解析::パッケージ宣言のファイル名;
use super::super::クレート依存の一覧def::クレート依存の一覧;
use super::super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use super::super::依存の白リスト;
use super::検査するエディターのクレートdef::検査するエディターのクレート;
use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;
use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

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
        Err(破れ) => panic!("テストの宣言から置き場所を求められない: {破れ}"),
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
    let ゲーム = 依存の白リスト::ゲームの実行ファイルのクレート名();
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
