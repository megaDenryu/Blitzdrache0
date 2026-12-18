//! @contract @see 参照パスの実在の検査が、バッククォートで囲んだ `_doc/`・`shaders/`・`crates/`・`xtask/` から始まる参照を、ソース配下のパスも含めて実在の確認の対象にすることを確かめる。
//! 参照: `_doc/設計/xtaskの検査器と道具の細かい仕様.md`「1. 規約の検査(cargo xtask conform)」

use std::error::Error;
use std::path::Path;

use crate::conform::ドキュメントの参照::参照パスの実在を検査する;
use crate::conform::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use crate::テストの一時ディレクトリdef::テストの一時ディレクトリ;
use crate::リポジトリのパス::リポジトリの中のパス;

#[test]
fn ソース配下のパスも抽出する() -> Result<(), Box<dyn Error>> {
    let 一時 = テストの一時ディレクトリ::try_new()?;
    let リポジトリ = リポジトリの中のパス::ルートから組み立てる(一時.ディレクトリ().clone());
    let 読み手 = リポジトリの中のソースの読み手::new(&リポジトリ);
    let 違反一覧 = 参照パスの実在を検査する(&読み手, Path::new("xtask/src/仮.rs"), "既定は`shaders/scene.slang`。実装は`crates/blitz_engine/src/lib.rs`と`xtask/src/main.rs`。");
    let 説明一覧: Vec<String> = 違反一覧.iter().map(|違反| 違反.説明.to_string()).collect();
    let 確かめる参照 = ["shaders/scene.slang", "crates/blitz_engine/src/lib.rs", "xtask/src/main.rs"];
    let 指摘のない参照: Vec<&str> = 確かめる参照.into_iter().filter(|参照| !説明一覧.iter().any(|説明| 説明.contains(*参照))).collect();
    assert!(指摘のない参照.is_empty(), "実在を確かめずに通った参照: {指摘のない参照:?} / 違反: {説明一覧:?}");
    Ok(())
}
