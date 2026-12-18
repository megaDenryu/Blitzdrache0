//! @explain @purpose @contract ドキュメントの規約の検査の入口: `cargo xtask conform-docs` のコンポジションルート。ドキュメントだけを直したときに効く検査(ドキュメントの中の節の参照の実在と、経過観察の記録の読めない行)だけを走らせ、終了コードへ写す。
//! `cargo xtask conform` は全クレートのソースまで検査するため、Markdown だけの変更のたびに走らせると、変更に関係しない検査の時間がかかる。
//! 見ないもの: `_doc/` のドキュメントが書いたパスの実在(`conform` も `_doc/` の Markdown をファイルごとの走査の対象にしていない)・ソースのコメントが書いたパスの実在・ソースの規約。ソースを直したときは `conform` を走らせる。

use std::process::ExitCode;

use super::error::規約検査Error;
use super::report::検査の報告;
use super::ドキュメントの節;
use super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use super::経過観察の記録;
use crate::リポジトリのパス::{リポジトリの中のパス, リポジトリの中の木を組み立てる};

pub fn ドキュメントの規約を検査する() -> ExitCode {
    match try_ドキュメントの違反を集める(&リポジトリの中の木を組み立てる()) {
        Ok(報告) => 報告.表示して終了コードを返す(),
        Err(破れ) => {
            eprintln!("[xtask] conform-docsの検査を実行できなかった: {破れ}");
            ExitCode::FAILURE
        }
    }
}

fn try_ドキュメントの違反を集める(リポジトリ: &リポジトリの中のパス) -> Result<検査の報告, 規約検査Error> {
    let 読み手 = リポジトリの中のソースの読み手::new(リポジトリ);
    let mut 違反list = ドキュメントの節::try_全ドキュメントを検査する(&読み手)?;
    違反list.extend(経過観察の記録::try_read記録のファイル(&読み手)?.違反list);
    Ok(検査の報告::new(違反list, Vec::new()))
}
