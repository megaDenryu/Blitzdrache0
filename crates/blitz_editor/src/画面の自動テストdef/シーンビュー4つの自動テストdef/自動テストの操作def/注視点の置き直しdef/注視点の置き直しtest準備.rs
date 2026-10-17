//! 注視点の据え直しの試験の準備: 試験が据え直しの中身(据え直すシーンビューの番号・据える注視点・寄せる距離)を確かめるための読み出し。製品のコードは据え直しを `apply開いているシーンビューへ` で当てるだけで、中身を読まないため、読み出しを試験のビルドだけに置く。

use blitz_chunk_editing_view::寄せる距離;
use blitz_editor_view::シーンビューの番号;
use blitz_math::{ワールド, 位置};

use super::注視点の置き直し;

impl 注視点の置き直し {
    pub(crate) fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }

    pub(crate) fn 注視点(&self) -> 位置<ワールド> {
        self.注視点
    }

    pub(crate) fn 寄せる距離(&self) -> 寄せる距離 {
        self.寄せる距離
    }
}
