//! @explain 種類の記号の出し方Kind: プロジェクトの木の名前の選択ボタンが、ファイルの行の前にファイルの種類の記号を出すかどうかの区別。

use blitz_design::{MValueObject, M不変Data};

/// @explain 種類の記号の出し方Kindとは、プロジェクトの木のファイルの行の名前の前に、ファイルの種類の記号を置くか置かないかの区別のことである。フォルダーの行は、どちらでも「フォルダー」の記号を置く。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 種類の記号の出し方Kind {
    /// @explain ファイルの行の前に、ファイルの種類の記号を置く(エクスプローラーのパネル)。
    出す,
    /// @explain ファイルの行の前に、種類の記号を置かない(ファイルを選ぶ画面は、選ぶ前のファイルの種類を見せない)。
    出さない,
}

impl M不変Data for 種類の記号の出し方Kind {}
impl MValueObject for 種類の記号の出し方Kind {}
