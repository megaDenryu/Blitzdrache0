//! @explain @purpose glTFのファイルと、glTFが相対URIで指すバッファ・画像の外部ファイルを読むときの失敗。
//!
//! 主のglTFファイルを読む失敗も、バッファと画像の外部ファイルを読む失敗も、「ファイルを読めない」は同じ値で表すため、
//! 原因の `std::io::Error` を文字列にせずそのまま運ぶ1つの型にまとめる。

use blitz_file::{名前の生成Error, 絶対ディレクトリパス, 絶対ファイルパス};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ソースのファイルのreadError {
    #[error("{gltfのディレクトリ} の glTF の uri {uri} を相対ファイルパスとして読めない: {原因}")]
    Uriが相対ファイルパスでない {
        gltfのディレクトリ: 絶対ディレクトリパス,
        uri: String,
        #[source]
        原因: 名前の生成Error,
    },
    #[error("{ファイル} を読めない: {原因}")]
    読めない {
        ファイル: 絶対ファイルパス,
        #[source]
        原因: std::io::Error,
    },
}
