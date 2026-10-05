//! ファイルごとの内容ハッシュの表を作れなかった理由。走査のどの段で何が破れたかを選択肢で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く(`acceptance/error.rs`の様式)。

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) enum 内容ハッシュの表のエラー {
    ディレクトリを開けなかった { パス: PathBuf, 誤り: std::io::Error },
    ディレクトリの走査に失敗した { パス: PathBuf, 誤り: std::io::Error },
    相対パスを求められなかった { パス: PathBuf }, // ルートの下にあるはずのパスがルートから始まっていない。到達すれば走査の起点が食い違っている
    ファイルを開けなかった { パス: PathBuf, 誤り: std::io::Error },
    ファイルを読めなかった { パス: PathBuf, 誤り: std::io::Error },
    畳む対象のファイルが1本も無い { ルート: PathBuf },
}

impl std::error::Error for 内容ハッシュの表のエラー {}

impl fmt::Display for 内容ハッシュの表のエラー {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ディレクトリを開けなかった { パス, 誤り } | Self::ファイルを開けなかった { パス, 誤り } => write!(書き手, "{}を開けなかった: {誤り}", パス.display()),
            Self::ディレクトリの走査に失敗した { パス, 誤り } => write!(書き手, "{}の走査に失敗した: {誤り}", パス.display()),
            Self::相対パスを求められなかった { パス } => write!(書き手, "{}の相対化に失敗した", パス.display()),
            Self::ファイルを読めなかった { パス, 誤り } => write!(書き手, "{}を読めなかった: {誤り}", パス.display()),
            Self::畳む対象のファイルが1本も無い { ルート } => write!(書き手, "{}の下に畳む対象のファイルが1本も無い", ルート.display()),
        }
    }
}
