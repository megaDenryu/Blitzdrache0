//! 置き場へ並べるError: 組んだ成果物を開発中のビルドの置き場へ並べ、ビルドの記録を書くときに失敗した理由。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。

use std::fmt;

use blitz_dev_build_record::{ビルドの記録のwriteError, ビルドの記録の組み立てError};
use blitz_file::{名前の生成Error, 絶対ファイルパス};

#[derive(Debug)]
pub(crate) enum 置き場へ並べるError {
    ファイル名にできない { 名前: String, 理由: 名前の生成Error },
    標準ライブラリのDLLが無い { パス: 絶対ファイルパス },
    識別値を計算できなかった { パス: 絶対ファイルパス, 誤り: std::io::Error },
    置き場を作れなかった { 置き場: String, 誤り: std::io::Error },
    写し先に書けなかった { 写し元: 絶対ファイルパス, 写し先: 絶対ファイルパス, 誤り: std::io::Error },
    記録を作れなかった(ビルドの記録の組み立てError),
    記録を書けなかった(ビルドの記録のwriteError),
}

impl std::error::Error for 置き場へ並べるError {}

impl fmt::Display for 置き場へ並べるError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ファイル名にできない { 名前, 理由 } => write!(書き手, "{名前} を置き場のファイル名にできない: {理由}"),
            Self::標準ライブラリのDLLが無い { パス } => write!(書き手, "取り込みの表に出た標準ライブラリのDLL {パス} が、組んだ toolchain の標準ライブラリの置き場に無い"),
            Self::識別値を計算できなかった { パス, 誤り } => write!(書き手, "{パス} の内容の識別値を計算できなかった: {誤り}"),
            Self::置き場を作れなかった { 置き場, 誤り } => write!(書き手, "置き場 {置き場} を作れなかった: {誤り}"),
            Self::写し先に書けなかった { 写し元, 写し先, 誤り } => {
                write!(書き手, "{写し元} を {写し先} へ写せなかった: {誤り}。置き場のエディターが動いていれば閉じてから、もう一度走らせる")
            }
            Self::記録を作れなかった(理由) => write!(書き手, "ビルドの記録を作れなかった: {理由}"),
            Self::記録を書けなかった(理由) => write!(書き手, "ビルドの記録を書けなかった: {理由}"),
        }
    }
}
