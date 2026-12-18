//! @explain ビルドの外部境界で起きる失敗を、失敗した操作ごとに区別する。

use std::{error::Error, fmt, io};

use blitz_file::{ルートの生成Error, 絶対ディレクトリパス};

#[derive(Debug)]
pub(crate) enum シェーダーのビルドError {
    シェーダーディレクトリを取得できない(ルートの生成Error),
    リポジトリのルートが無い(絶対ディレクトリパス),
    出力先を取得できない(ルートの生成Error),
    シェーダーディレクトリを読めない(io::Error),
    コンパイラが見つからない,
    コンパイラを起動できない(io::Error),
    エントリをコンパイルできない { エントリ名: &'static str, 標準エラー出力: String },
}

impl fmt::Display for シェーダーのビルドError {
    fn fmt(&self, 表示先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::シェーダーディレクトリを取得できない(誤り) => write!(表示先, "CARGO_MANIFEST_DIR環境変数からこのクレートのディレクトリを作れない: {誤り}"),
            Self::リポジトリのルートが無い(パッケージディレクトリ) => write!(表示先, "{パッケージディレクトリ} の2つ上にリポジトリのルートが無い"),
            Self::出力先を取得できない(誤り) => write!(表示先, "OUT_DIR環境変数から出力先を作れない: {誤り}"),
            Self::シェーダーディレクトリを読めない(誤り) => write!(表示先, "shaders/ディレクトリの読み取りに失敗した: {誤り}"),
            Self::コンパイラが見つからない => write!(表示先, "slangcが見つからない。VULKAN_SDK環境変数を確認するか、PATHにslangcを追加すること"),
            Self::コンパイラを起動できない(誤り) => write!(表示先, "slangcの起動に失敗した: {誤り}"),
            Self::エントリをコンパイルできない { エントリ名, 標準エラー出力 } => write!(表示先, "slangcが{エントリ名}のコンパイルに失敗した:\n{標準エラー出力}"),
        }
    }
}

impl Error for シェーダーのビルドError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::シェーダーディレクトリを取得できない(誤り) | Self::出力先を取得できない(誤り) => Some(誤り),
            Self::シェーダーディレクトリを読めない(誤り) | Self::コンパイラを起動できない(誤り) => Some(誤り),
            Self::コンパイラが見つからない | Self::リポジトリのルートが無い(_) | Self::エントリをコンパイルできない { .. } => None,
        }
    }
}
