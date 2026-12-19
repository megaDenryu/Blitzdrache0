//! @explain @purpose @contract 目録の書き出し: 起動引数からプロジェクトフォルダーのパスを受け取り、渡された目録に載せる型の一覧を目録にして、プロジェクトフォルダーの作業フォルダー(`.blitz/`。無ければ作る)の下の、目録のクレートが宣言したパスへ書く工程。受け取るのは実行ファイルの名前を除いた起動引数、返すのは書き出したファイルのパスである。
//! 目録を作り終えてから書くので、記述に変換できない宣言や識別子の重複、trait の登録漏れなどがあれば、既存の目録のファイルはそのまま残る。書くときは一時ファイル経由で置き換え、書き込み途中のファイルを見せない。

use std::ffi::OsString;

use blitz_editor_core::プロジェクトフォルダー;
use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};
use blitz_game_catalog::{目録のファイルのパス, 目録に載せる型List};

use crate::目録のwrite_error::目録のwriteError;

// @explain @contract 起動引数のプロジェクトフォルダーへ、渡された一覧から作った目録を書き出す。引数が1つでないか、フォルダーが無いか、目録を作れないか、書き込めなければエラーを返す。
pub(crate) fn try_write目録のファイル(引数list: impl IntoIterator<Item = OsString>, 目録に載せる型: 目録に載せる型List) -> Result<絶対ファイルパス, 目録のwriteError> {
    let mut 引数list = 引数list.into_iter();
    let (Some(プロジェクトフォルダーの引数), None) = (引数list.next(), 引数list.next()) else {
        return Err(目録のwriteError::引数の数が合わない);
    };
    let プロジェクトのディレクトリ = 絶対ディレクトリパス::try_from起動引数(プロジェクトフォルダーの引数).map_err(目録のwriteError::プロジェクトフォルダーを絶対パスにできない)?;
    if !プロジェクトのディレクトリ.在るか() {
        return Err(目録のwriteError::プロジェクトフォルダーが無い(プロジェクトのディレクトリ));
    }
    let 目録 = 目録に載せる型.try_into目録().map_err(目録のwriteError::目録を作れない)?;
    let 作業フォルダー = プロジェクトフォルダー::new(プロジェクトのディレクトリ).作業フォルダーのディレクトリ();
    作業フォルダー.try_ディレクトリを作る().map_err(|理由| 目録のwriteError::作業フォルダーを作れない {
        フォルダー: 作業フォルダー.clone(), 理由
    })?;
    let 目録のファイル = 目録のファイルのパス::ルートから組み立てる(作業フォルダー).目録のファイル().clone();
    目録のファイル.try_一時ファイル経由で書き込む(目録.to目録のファイルの中身().as_bytes()).map_err(|理由| 目録のwriteError::ファイルに書けない {
        ファイル: 目録のファイル.clone(), 理由
    })?;
    Ok(目録のファイル)
}
