//! 札の色: 見本のコンポーネント `札` の欄の型。欄の選択肢の derive を付け、目録では選択肢の欄になる。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_derive::欄の選択肢;

/// 札の色とは、見本の札を塗る色の選択肢のことである。既定値は赤である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, 欄の選択肢)]
pub enum 札の色 {
    /// 赤。
    #[既定値]
    赤,
    /// 青。
    青,
    /// 緑。
    緑,
}

impl M不変Data for 札の色 {}
impl MValueObject for 札の色 {}
