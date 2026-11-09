//! glTFのバイト列をgltfクレートが解析できなかった失敗。
//!
//! `gltf::Error` を公開の列挙の選択肢へ直接置かず、私有のフィールドで運ぶ。glTFの型をこのクレートの公開の形へ出さないためである。

use thiserror::Error;

#[derive(Debug, Error)]
#[error("{0}")]
pub struct ソースのglTFのparseError(#[source] gltf::Error);

impl ソースのglTFのparseError {
    pub(crate) fn from解析の誤り(誤り: gltf::Error) -> Self {
        Self(誤り)
    }
}
