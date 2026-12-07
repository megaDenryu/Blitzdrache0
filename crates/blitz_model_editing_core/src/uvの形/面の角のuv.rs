//! 面の角のUV: 面の角1つの UV。まだ置いていないか、置いた UV の位置か。

use blitz_design::{MValueObject, M不変Data};

use super::UVの位置;

/// 面の角のUVとは、面の角1つの UV であり、まだ置いていないか(`未設定`)、置いた UV の位置かのどちらかのことである。UV が無い状態を、有効な (0, 0) と区別する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 面の角のUV {
    /// UV をまだ置いていない。
    未設定,
    /// 置いた UV の位置。
    置いた(UVの位置),
}

impl M不変Data for 面の角のUV {}
impl MValueObject for 面の角のUV {}
