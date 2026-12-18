//! @contract @explain 参照元の行: 参照元の一覧の1行。参照元のファイルの表記と、その行を開けるかを持つ。開けるかは、行を作る時点と、中身が替わった時点に決め直し、描画のたびに調べない。

use super::エクスプローラーの中身def::エクスプローラーの中身;

/// @proof @contract 参照元の行とは、参照元の一覧の1行の、ファイルの斜線で区切った表記と、その行をエディターで開けるかの組のことである。木に出していない行(中身に行が無い)と、開けない理由を持つ行は、開けない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 参照元の行 {
    表記: String,
    開けるか: bool,
}

impl 参照元の行 {
    /// @contract 表記と中身から作る。中身がまだ無いときは、開けない。
    pub(super) fn from表記と中身(表記: String, 中身: Option<&エクスプローラーの中身>) -> Self {
        let 開けるか = 中身.and_then(|中身| 中身.findファイル(&表記)).is_some_and(|ファイル| ファイル.開けない理由().is_none());
        Self { 表記, 開けるか }
    }

    /// @explain @contract 新しい中身に照らして、開けるかを決め直した行。表記は同じである。
    pub(super) fn to中身に照らし直した(&self, 中身: &エクスプローラーの中身) -> Self {
        Self::from表記と中身(self.表記.clone(), Some(中身))
    }

    /// @explain ファイルの斜線で区切った表記。
    pub(super) fn 表記(&self) -> &str {
        &self.表記
    }

    pub(super) fn 開けるか(&self) -> bool {
        self.開けるか
    }
}
