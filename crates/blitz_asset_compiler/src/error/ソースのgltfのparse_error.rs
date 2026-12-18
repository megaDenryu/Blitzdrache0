//! @explain @purpose glTFのバイト列をgltfクレートが解析できなかった失敗。
//!
//! `gltf::Error` を公開の列挙の選択肢へ直接置かず、私有のフィールドで運ぶ。glTFの型をこのクレートの公開の形へ出さないためである。

use thiserror::Error;

#[derive(Debug, Error)]
#[error(transparent)]
pub struct ソースのglTFのparseError(gltf::Error);

impl ソースのglTFのparseError {
    pub(crate) fn from解析の原因(原因: gltf::Error) -> Self {
        Self(原因)
    }
}
