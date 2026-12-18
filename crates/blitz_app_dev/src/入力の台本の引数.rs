//! @explain @coupled @purpose 入力の台本の引数: 開発用の実行ファイルだけが受ける起動引数 `--input-script <台本のファイル>` を、本体へ渡す起動引数のListから取り除き、台本のファイルを読んで入力の台本にする。
//! 本体はこの引数名を知らないため、取り除いた残りをそのまま本体の入口へ渡す。引数名を英字にするのは、本体の起動引数(`--frames` など)と並べて書く外部との約束だからである。

use blitz_file::{ルートの生成Error, 絶対ファイルパス};
use thiserror::Error;

use crate::入力の台本def::{入力の台本, 入力の台本のparseError};

const 入力の台本の引数名: &str = "--input-script";

/// @explain 入力の台本のreadErrorとは、`--input-script` の後のファイルから入力の台本を作れなかった理由のことである。
#[derive(Debug, Error)]
pub(crate) enum 入力の台本のreadError {
    #[error("{} の後に台本のファイルが無い", 入力の台本の引数名)]
    台本のファイルが無い,
    #[error("{} の台本のファイルのパスを作れない: {}", 入力の台本の引数名, .0)]
    パスを作れない(ルートの生成Error),
    #[error("入力の台本のファイルを読めない: {パス}: {理由}")]
    ファイルを読めない { パス: 絶対ファイルパス, 理由: std::io::Error },
    #[error(transparent)]
    台本を読めない(#[from] 入力の台本のparseError),
}

/// @explain 起動引数のListから `--input-script <台本のファイル>` を取り除き、台本のファイルを読んで作った入力の台本と、本体へ渡す残りの起動引数を返す。この引数が無ければ台本は無く、起動引数はそのまま返る。
pub(crate) fn try_read入力の台本と残りの引数(引数list: Vec<String>) -> Result<(Option<入力の台本>, Vec<String>), 入力の台本のreadError> {
    let Some(引数名の位置) = 引数list.iter().position(|引数| 引数 == 入力の台本の引数名) else {
        return Ok((None, 引数list));
    };
    let mut 残りの引数list = 引数list;
    let 台本の引数list: Vec<String> = 残りの引数list.drain(引数名の位置..(引数名の位置 + 2).min(残りの引数list.len())).collect();
    let Some(ファイルの引数) = 台本の引数list.get(1) else {
        return Err(入力の台本のreadError::台本のファイルが無い);
    };
    let パス = 絶対ファイルパス::try_from起動引数(ファイルの引数).map_err(入力の台本のreadError::パスを作れない)?;
    let 文字列 = パス.try_read文字列().map_err(|理由| 入力の台本のreadError::ファイルを読めない { パス: パス.clone(), 理由 })?;
    Ok((Some(入力の台本::try_parse文字列(&文字列)?), 残りの引数list))
}
