//! 起動引数が選んだ見え方の方式どうしの不整合を、起動引数の解析エラーとして起動エラーへ写す。

use super::起動Error;
use crate::cli::起動引数の解析Error;
use blitz_appearance::フレームの組み立ての整合の確認Error;

impl From<フレームの組み立ての整合の確認Error> for 起動Error {
    fn from(不整合: フレームの組み立ての整合の確認Error) -> Self {
        match 不整合 {
            フレームの組み立ての整合の確認Error::局所可視性補正が深度プリパスを要る => 起動引数の解析Error::局所可視性補正が深度プリパスを要る.into(),
            フレームの組み立ての整合の確認Error::時間再構成がポスト処理を要る => 起動引数の解析Error::時間再構成がポスト処理を要る.into(),
        }
    }
}
