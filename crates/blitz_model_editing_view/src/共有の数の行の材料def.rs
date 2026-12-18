//! @explain モデル編集のパネルで、形の共有の数と共有を外すボタンを出す行の材料。

use blitz_prefab_editing_core::共有の数;

use crate::形の共有を外す押下def::形の共有を外す押下;

// @proof 共有の数の行の材料とは、映している形の共有の数と、共有を外す対象を指す押下の組のことである。
pub(crate) struct 共有の数の行の材料 {
    pub(crate) 共有の数: 共有の数,
    pub(crate) 押下: 形の共有を外す押下,
}
