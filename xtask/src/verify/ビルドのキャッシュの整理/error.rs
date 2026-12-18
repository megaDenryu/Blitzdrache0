//! @explain @purpose ビルドの中間データの掃除が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//! 様式は`ファイルの走査/error.rs`に倣い、外部クレートへ依存せず手書きの列挙と`Display`で書く。

use std::path::PathBuf;

#[derive(Debug)]
pub(crate) enum 掃除Error {
    ディレクトリを読めなかった { ディレクトリ: PathBuf, 誤り: std::io::Error },
    ディレクトリを消せなかった { ディレクトリ: PathBuf, 誤り: std::io::Error },
    出力の木を決められなかった(blitz_file::ルートの生成Error),
}

impl std::error::Error for 掃除Error {}

impl std::fmt::Display for 掃除Error {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ディレクトリを読めなかった { ディレクトリ, 誤り } => {
                write!(書き手, "{}の読み取りに失敗した: {誤り}", ディレクトリ.display())
            }
            Self::ディレクトリを消せなかった { ディレクトリ, 誤り } => {
                write!(書き手, "{}の削除に失敗した: {誤り}", ディレクトリ.display())
            }
            Self::出力の木を決められなかった(理由) => write!(書き手, "いまのビルドが使っている出力の木を決められなかった: {理由}"),
        }
    }
}
