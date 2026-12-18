//! @explain 材質スロット割当: 1つの材質スロットIDへ実際の材質を対応させた1件。

use super::マテリアルデータdef::マテリアルデータ;
use super::材質スロットの識別子::材質スロットID;

#[derive(Debug, Clone, PartialEq)]
pub struct 材質スロット割当 {
    pub スロット: 材質スロットID,
    pub マテリアル: マテリアルデータ,
}
