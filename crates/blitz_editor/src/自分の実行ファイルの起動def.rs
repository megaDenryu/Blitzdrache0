//! @explain @contract 自分の実行ファイルを、引数なしか引数付きで別のプロセスとして起動する境界。呼び出し側は起動の成功だけを受け、終了を待たない。

use std::{ffi::OsStr, process::Command};

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 自分の実行ファイルの起動Error {
    #[error("動いている実行ファイルのパスを取得できなかった: {0}")]
    実行ファイルのパスを取得できなかった(std::io::Error),
    #[error("実行ファイルを別のプロセスとして起動できなかった: {0}")]
    プロセスを起動できなかった(std::io::Error),
}

/// @explain 自分の実行ファイルを、引数なしで別のプロセスとして起動する。引数なしの起動はブリッツランチャーである。
pub(crate) fn try_引数なしで起動する() -> Result<(), 自分の実行ファイルの起動Error> {
    try_引数を付けて起動する(std::iter::empty::<&OsStr>())
}

pub(crate) fn try_引数を付けて起動する(引数: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<(), 自分の実行ファイルの起動Error> {
    let 実行ファイル = std::env::current_exe().map_err(自分の実行ファイルの起動Error::実行ファイルのパスを取得できなかった)?;
    Command::new(実行ファイル).args(引数).spawn().map(|_| ()).map_err(自分の実行ファイルの起動Error::プロセスを起動できなかった)
}
