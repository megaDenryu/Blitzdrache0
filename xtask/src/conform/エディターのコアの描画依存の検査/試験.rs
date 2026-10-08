//! この試験は、経由の依存の反例と、解析失敗を報告する契約を確かめる。

use std::path::Path;

use super::super::cargo_toml_parse::パッケージ宣言のファイル名;
use super::super::クレート依存の一覧の定義::クレート依存の一覧;
use super::{一覧から検査する, 描画を知らないコア, 禁じる描画クレート};

fn コアの宣言がある一覧を作る(依存節: &str) -> クレート依存の一覧 {
    let mut 一覧 = クレート依存の一覧::生成する();
    for 名前 in 描画を知らないコア {
        宣言を足す(&mut 一覧, 名前, 依存節);
    }
    一覧
}

fn 宣言を足す(一覧: &mut クレート依存の一覧, 名前: &str, 依存節: &str) {
    let パス = Path::new(名前).join(パッケージ宣言のファイル名);
    一覧.宣言を足す(&パス, &format!("[package]\nname = \"{名前}\"\n{依存節}"));
}

#[test]
fn 経由の依存を一つ足すと経路付きで落ちる() {
    let 依存節 = "[dependencies]\nmiddle = { path = \"../middle\" }\n";
    let mut 変更前 = コアの宣言がある一覧を作る(依存節);
    宣言を足す(&mut 変更前, "middle", "");
    assert!(一覧から検査する(変更前, Path::new("crates")).違反一覧().is_empty());
    let mut 変更後 = コアの宣言がある一覧を作る(依存節);
    宣言を足す(&mut 変更後, "middle", &format!("[dependencies]\n{禁じる描画クレート} = \"1\"\n"));
    let 報告 = 一覧から検査する(変更後, Path::new("crates"));
    assert_eq!(報告.違反一覧().len(), 描画を知らないコア.len());
    for (違反, コア) in 報告.違反一覧().iter().zip(描画を知らないコア) {
        assert!(違反.説明.contains(&format!("{コア} → middle → {禁じる描画クレート}")));
    }
}

#[test]
fn 直接の依存と対象環境別の依存も落ちる() {
    for 見出し in ["[dependencies]", "[target.'cfg(windows)'.dependencies]"] {
        let 一覧 = コアの宣言がある一覧を作る(&format!("{見出し}\n{禁じる描画クレート} = \"1\"\n"));
        let 報告 = 一覧から検査する(一覧, Path::new("crates"));
        assert_eq!(報告.違反一覧().len(), 描画を知らないコア.len());
        assert!(報告.違反一覧()[0].説明.contains(&format!("{} → {禁じる描画クレート}", 描画を知らないコア[0])));
    }
}

#[test]
fn 循環と外部依存と開発用依存は描画の違反にしない() {
    let mut 一覧 = コアの宣言がある一覧を作る(&format!("[dependencies]\nmiddle = \"1\"\nexternal = \"1\"\n[dev-dependencies]\n{禁じる描画クレート} = \"1\"\n"));
    宣言を足す(&mut 一覧, "middle", &format!("[dependencies]\n{} = \"1\"\n", 描画を知らないコア[0]));
    assert!(一覧から検査する(一覧, Path::new("crates")).違反一覧().is_empty());
}

#[test]
fn 解析失敗を違反と件数の両方へ載せる() {
    for 内容 in [
        "壊れた宣言",
        "[package]\nname = \"bad\"\n[dependencies]\nmissing_equals",
        "[package]\nname = \"bad\"\n[dependencies]\nalias = { package = \"blitz_render\" }",
        "[package]\nname = \"bad\"\n[dependencies.alias]\npath = \"x\"",
    ] {
        let mut 一覧 = コアの宣言がある一覧を作る("");
        一覧.宣言を足す(Path::new(パッケージ宣言のファイル名), 内容);
        let 報告 = 一覧から検査する(一覧, Path::new("crates"));
        assert_eq!(報告.違反一覧().len(), 1);
        assert!(報告.違反一覧()[0].説明.contains("解析できない"));
        assert_eq!(報告.検査した件数一覧()[0].件数(), 描画を知らないコア.len() + 1);
    }
}

#[test]
fn コアの宣言が無いと落ちる() {
    assert_eq!(一覧から検査する(クレート依存の一覧::生成する(), Path::new("crates")).違反一覧().len(), 描画を知らないコア.len());
}
