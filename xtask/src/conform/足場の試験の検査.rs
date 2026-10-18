//! 足場の試験の検査の入口: `cargo xtask scaffold-check` のコンポジションルート。守る試験の置き場の外にある試験の関数を全部列挙し、1つでもあれば非0で終わる。
//! `cargo xtask conform` に入れないのは、足場の試験が実装の途中では残ってよく、`cargo xtask verify --before-merge` だけがマージの前に落とすためである。
//! 参照: CLAUDE.md「テストの方針」

#[path = "足場の試験の検査/置き場の外の試験.rs"]
mod 置き場の外の試験;

use std::process::ExitCode;

use super::error::規約検査Error;
use super::violation::違反;
use super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use crate::ファイルの走査;
use crate::リポジトリのパス::{リポジトリの中のパス, リポジトリの中の木を組み立てる};

pub(crate) use 置き場の外の試験::{find置き場の外の試験, 置き場の外の試験の位置};

pub fn 足場の試験の残りを検査する() -> ExitCode {
    match try_置き場の外の試験を集める(&リポジトリの中の木を組み立てる()) {
        Ok(位置一覧) => 結果を表示して終了コードを返す(&位置一覧),
        Err(破れ) => {
            eprintln!("[xtask] scaffold-checkの検査を実行できなかった: {破れ}");
            ExitCode::FAILURE
        }
    }
}

fn try_置き場の外の試験を集める(リポジトリ: &リポジトリの中のパス) -> Result<Vec<置き場の外の試験の位置>, 規約検査Error> {
    let 検査対象の木 = [リポジトリ.クレート置き場().このディレクトリ(), リポジトリ.開発ツールのパッケージ().ソース().このディレクトリ()];
    let ファイル一覧 = ファイルの走査::try_リポジトリの中の木の下を集める(リポジトリ, &検査対象の木, &["rs"])?;
    let 読み手 = リポジトリの中のソースの読み手::new(リポジトリ);
    let mut 位置一覧 = Vec::new();
    for パス in &ファイル一覧 {
        位置一覧.extend(find置き場の外の試験(パス, &読み手.try_読む(パス)?));
    }
    Ok(位置一覧)
}

fn 結果を表示して終了コードを返す(位置一覧: &[置き場の外の試験の位置]) -> ExitCode {
    if 位置一覧.is_empty() {
        println!("[xtask] scaffold-check: 守る試験の置き場の外に試験の関数は無い");
        return ExitCode::SUCCESS;
    }
    println!("[xtask] scaffold-check: 守る試験の置き場の外に試験の関数が{}件ある", 位置一覧.len());
    for 位置 in 位置一覧.iter().filter(|位置| 位置.足場の試験の消し忘れか()) {
        println!("{}", 違反::行単位(位置.パス().to_path_buf(), 位置.行番号(), "足場の試験の消し忘れ".to_string()));
    }
    for 位置 in 位置一覧.iter().filter(|位置| !位置.足場の試験の消し忘れか()) {
        println!("{}", 違反::行単位(位置.パス().to_path_buf(), 位置.行番号(), "守る試験の置き場の外の試験".to_string()));
    }
    let 消し忘れの件数 = 位置一覧.iter().filter(|位置| 位置.足場の試験の消し忘れか()).count();
    println!("[xtask] 足場の試験の消し忘れ{消し忘れの件数}件、置き場の外のその他の試験{}件", 位置一覧.len() - 消し忘れの件数);
    println!("理由: CLAUDE.md「テストの方針」により、足場の試験はマージの前に消し、守る試験は src/テストツール/ に置く");
    ExitCode::FAILURE
}
