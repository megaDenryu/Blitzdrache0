//! @explain 起動引数が選んだ見え方の方式どうしの不整合を、起動引数の解析エラーとして起動エラーへ変換する。

use super::起動Error;
use crate::cli::起動引数の解析Error;
use blitz_appearance::フレームの組み立ての整合の確認Error;

impl From<フレームの組み立ての整合の確認Error> for 起動Error {
    fn from(不整合: フレームの組み立ての整合の確認Error) -> Self {
        match 不整合 {
            フレームの組み立ての整合の確認Error::局所可視性補正に深度プリパスが必要 => 起動引数の解析Error::局所可視性補正に深度プリパスが必要.into(),
            フレームの組み立ての整合の確認Error::時間再構成に後処理が必要 => 起動引数の解析Error::時間再構成に後処理が必要.into(),
        }
    }
}
