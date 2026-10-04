//! ビルドの外部境界で起きる失敗を、失敗した操作ごとに区別する。

use std::{env::VarError, error::Error, fmt, io};

#[derive(Debug)]
pub(crate) enum シェーダービルドエラー {
    シェーダーの置き場を取得できない(VarError),
    出力先を取得できない(VarError),
    シェーダーの置き場を読めない(io::Error),
    コンパイラが見つからない,
    コンパイラを起動できない(io::Error),
    エントリをコンパイルできない { エントリ名: &'static str, 標準エラー出力: String },
    静的値の宣言を書けない(io::Error),
}

impl fmt::Display for シェーダービルドエラー {
    fn fmt(&self, 表示先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::シェーダーの置き場を取得できない(誤り) => write!(表示先, "CARGO_MANIFEST_DIR環境変数が取得できない: {誤り}"),
            Self::出力先を取得できない(誤り) => write!(表示先, "OUT_DIR環境変数が取得できない: {誤り}"),
            Self::シェーダーの置き場を読めない(誤り) => write!(表示先, "shaders/ディレクトリの読み取りに失敗した: {誤り}"),
            Self::コンパイラが見つからない => write!(表示先, "slangcが見つからない。VULKAN_SDK環境変数を確認するか、PATHにslangcを追加すること"),
            Self::コンパイラを起動できない(誤り) => write!(表示先, "slangcの起動に失敗した: {誤り}"),
            Self::エントリをコンパイルできない { エントリ名, 標準エラー出力 } => write!(表示先, "slangcが{エントリ名}のコンパイルに失敗した:\n{標準エラー出力}"),
            Self::静的値の宣言を書けない(誤り) => write!(表示先, "埋め込みシェーダーの静的値の宣言を書き出せない: {誤り}"),
        }
    }
}

impl Error for シェーダービルドエラー {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::シェーダーの置き場を取得できない(誤り) | Self::出力先を取得できない(誤り) => Some(誤り),
            Self::シェーダーの置き場を読めない(誤り) | Self::コンパイラを起動できない(誤り) | Self::静的値の宣言を書けない(誤り) => Some(誤り),
            Self::コンパイラが見つからない | Self::エントリをコンパイルできない { .. } => None,
        }
    }
}
