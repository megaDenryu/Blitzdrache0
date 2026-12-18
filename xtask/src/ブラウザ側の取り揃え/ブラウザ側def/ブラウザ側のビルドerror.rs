//! @explain @coupled ブラウザ側のビルドError: ブラウザ側を取り揃えてビルドできなかった理由。開発用のコマンド(`editor-browser`)とインストーラーの組み立てが受ける。

use std::fmt;
use std::process::ExitStatus;

use blitz_file::絶対ディレクトリパス;

use super::ブラウザ側の取り揃えError;

/// @explain ブラウザ側のビルドErrorとは、材料を揃えられなかったか、ブラウザ側の型を書き出せなかったか、`npm run build` を起動できなかったか失敗したか、成功したのにビルド結果が無かったことである。
#[derive(Debug)]
pub(crate) enum ブラウザ側のビルドError {
    取り揃えられなかった(ブラウザ側の取り揃えError),
    型を書き出せなかった(String),
    起動できなかった(std::io::Error),
    失敗した(ExitStatus),
    ビルド結果が無い(絶対ディレクトリパス),
}

impl fmt::Display for ブラウザ側のビルドError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::取り揃えられなかった(理由) => write!(書き先, "ブラウザ側の材料を揃えられなかった: {理由}"),
            Self::型を書き出せなかった(理由) => write!(書き先, "ブラウザ側の型を書き出せなかった: {理由}"),
            Self::起動できなかった(誤り) => write!(書き先, "npm run build を起動できなかった({誤り})。Node.js と npm が使えるか確かめる"),
            Self::失敗した(終了状態) => write!(書き先, "npm run build が失敗した({終了状態})"),
            Self::ビルド結果が無い(ディレクトリ) => write!(書き先, "npm run build は成功したが、ビルド結果 {ディレクトリ} が無い"),
        }
    }
}
