//! ファイルごとの内容ハッシュの表を作れなかった理由。走査のどこで何が破れたかを選択肢で言う。
//!
//! xtaskはthiserrorへ依存していないため、手書きのenumと`Display`で書く(`acceptance/error.rs`の様式)。

use std::fmt;

use blitz_asset_compiler::生成台帳の読み書きError;
use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

#[derive(Debug)]
pub(crate) enum 内容ハッシュの表の生成Error {
    ディレクトリを開けなかった { パス: 絶対ディレクトリパス, 誤り: std::io::Error },
    相対パスを求められなかった { パス: 絶対ファイルパス }, // ルートの下にあるはずのパスがルートから始まっていないか、名前の規則を破る
    ファイルを畳めなかった(生成台帳の読み書きError),       // 内容ハッシュの畳み込みがファイルを開けなかったか読めなかった
    畳む対象のファイルが1本も無い { ルート: 絶対ディレクトリパス },
}

impl std::error::Error for 内容ハッシュの表の生成Error {}

impl fmt::Display for 内容ハッシュの表の生成Error {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ディレクトリを開けなかった { パス, 誤り } => write!(書き手, "{パス}を開けなかった: {誤り}"),
            Self::相対パスを求められなかった { パス } => write!(書き手, "{パス}の相対化に失敗した"),
            Self::ファイルを畳めなかった(破れ) => write!(書き手, "ファイルの内容ハッシュを求められなかった: {破れ}"),
            Self::畳む対象のファイルが1本も無い { ルート } => write!(書き手, "{ルート}の下に畳む対象のファイルが1本も無い"),
        }
    }
}
