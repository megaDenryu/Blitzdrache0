//! 目録の書き出し: 起動引数からプロジェクトフォルダーを読み、ゲームのクレートの目録に載せる型の一覧を目録にして、目録のクレートが宣言したパスへ書く工程。受け取るのは実行ファイルの名前を除いた起動引数、返すのは書いたファイルである。
//! 目録を作り終えてから書くので、記述にできない宣言と不変の識別子の重なりがあれば、前に書いた目録のファイルは残る。書くときは一時ファイルを経て置き換え、書きかけのファイルを見せない。

use std::ffi::OsString;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};
use blitz_game_catalog::目録のファイルのパス;

use crate::目録のwriteerrordef::目録のwriteError;

// 起動引数のプロジェクトフォルダーへ目録を書き出す。引数がプロジェクトフォルダーの1つでないか、フォルダーが無いか、目録を作れないか、書けなければ断る。
pub(crate) fn try_引数のプロジェクトフォルダーへ目録を書き出す(引数list: impl IntoIterator<Item = OsString>) -> Result<絶対ファイルパス, 目録のwriteError> {
    let mut 引数list = 引数list.into_iter();
    let (Some(プロジェクトフォルダーの引数), None) = (引数list.next(), 引数list.next()) else {
        return Err(目録のwriteError::引数が合わない);
    };
    let プロジェクトフォルダー = 絶対ディレクトリパス::try_from起動引数(プロジェクトフォルダーの引数).map_err(目録のwriteError::プロジェクトフォルダーのパスが合わない)?;
    if !プロジェクトフォルダー.在るか() {
        return Err(目録のwriteError::プロジェクトフォルダーが無い(プロジェクトフォルダー));
    }
    let 目録 = blitz_game_rules::目録に載せる型list().try_into目録().map_err(目録のwriteError::目録を作れない)?;
    let 目録のファイル = 目録のファイルのパス::ルートから組み立てる(プロジェクトフォルダー).目録のファイル().clone();
    目録のファイル
        .try_一時ファイル経由で書き込む(目録.to目録のファイルの中身().as_bytes())
        .map_err(|理由| 目録のwriteError::ファイルに書けない { ファイル: 目録のファイル.clone(), 理由 })?;
    Ok(目録のファイル)
}

#[cfg(test)]
#[path = "目録の書き出し/目録の書き出し足場tests.rs"]
mod 目録の書き出し足場tests;
