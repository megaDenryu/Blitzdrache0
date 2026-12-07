//! コピー先の確認Error: ディレクトリの中身のコピーが、コピー先を作成する前に使えないと判定した理由。
//!
//! 操作は `std::io::Error` へ `From` で変換して返す。変換先の種類は `std::io::ErrorKind::InvalidInput` である。呼び手は `std::io::Error` の `get_ref` か `into_inner` を `downcast` して、この理由を取り出せる。
//! 標準ライブラリの `std::io::Error` へ包むのは、操作の失敗の型(`std::io::Result`)を、コピー元の列挙やコピー途中の失敗と同じにそろえるためである。

use std::fmt;

/// コピー先をコピー元の中身の配置先として使えない理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum コピー先の確認Error {
    /// コピー先がコピー元と同じディレクトリである。
    コピー元と同じである {
        /// コピー元の表記。
        コピー元: String,
        /// コピー先の表記。
        コピー先: String,
    },
    /// コピー先がコピー元の内側にある。コピーすると、コピー先をさらに内側へコピーし続ける。
    コピー元の内側にある {
        /// コピー元の表記。
        コピー元: String,
        /// コピー先の表記。
        コピー先: String,
    },
    /// コピー先の存在しないパス部分が、親ディレクトリを参照する成分(`..`)を含む。参照先がコピー元の内側か外かを、存在しないパスからは判定できない。
    未作成パスが親ディレクトリを指している {
        /// コピー先の表記。
        コピー先: String,
    },
}

impl fmt::Display for コピー先の確認Error {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::コピー元と同じである { コピー元, コピー先 } => write!(フォーマッタ, "コピー先 {コピー先} がコピー元 {コピー元} と同じディレクトリである"),
            Self::コピー元の内側にある { コピー元, コピー先 } => write!(フォーマッタ, "コピー先 {コピー先} がコピー元 {コピー元} の内側にある"),
            Self::未作成パスが親ディレクトリを指している { コピー先 } => write!(フォーマッタ, "コピー先 {コピー先} の存在しないパス部分が親ディレクトリを参照する成分を含む"),
        }
    }
}

impl std::error::Error for コピー先の確認Error {}

impl From<コピー先の確認Error> for std::io::Error {
    fn from(理由: コピー先の確認Error) -> Self {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, 理由)
    }
}
