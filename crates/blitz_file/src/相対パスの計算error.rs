//! @explain 相対パスの計算Error: 基準のディレクトリから、対象のディレクトリかファイルまでの相対パスを作れなかった理由。
//!
//! 理由を使わない呼び手は、相対ディレクトリパスと相対ファイルパスの `calc基準から〜への相対` で、理由を捨てて無いとして受ける。

use std::fmt;

use super::名前を作れない理由def::名前の生成Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 相対パスの計算Error {
    /// @explain @external 対象が基準のディレクトリの下に無い。Windows では、大文字と小文字の違いと、長いパスの接頭辞(`\?\`)の有無の違いは、同じ場所として扱う。
    基準の下に無い,
    親へ出る成分を含む,
    /// @explain 対象のファイルのパスが、名前でないもの(根か `..`)で終わり、ファイル名を取れない。
    ファイル名を持たない,
    名前の規則を破る(名前の生成Error),
    UTF8でない名前を含む,
}

impl fmt::Display for 相対パスの計算Error {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::基準の下に無い => フォーマッタ.write_str("対象が基準のディレクトリの下に無い"),
            Self::親へ出る成分を含む => フォーマッタ.write_str("対象のパスが親のディレクトリへ出る成分を含む"),
            Self::ファイル名を持たない => フォーマッタ.write_str("対象のパスの最後がファイル名でない"),
            Self::名前の規則を破る(理由) => write!(フォーマッタ, "対象のパスの名前が規則を破る: {理由}"),
            Self::UTF8でない名前を含む => フォーマッタ.write_str("対象のパスが UTF-8 で表せない名前を含む"),
        }
    }
}

impl std::error::Error for 相対パスの計算Error {}
