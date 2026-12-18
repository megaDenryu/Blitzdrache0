//! @purpose 散布のパネルの変更: 散布のパネルの部品か呼び出し側(層6)が通知する、散布のパネルへの1回の変更。

use blitz_chunk_editing_core::散布の位置の計算::散布の最小間隔;
use blitz_design::{MValueObject, M不変Data};

use crate::散布の表示内容;

#[derive(Debug, Clone, PartialEq)]
pub enum 散布のパネルの変更 {
    最小間隔のつまみを動かした(散布の最小間隔),
    /// @explain 最小間隔のつまみを離した(キーで値を変えたときを含む)。
    最小間隔のつまみを離した(散布の最小間隔),
    再ベイクを押した,
    /// @contract 層6がファイルか編集中のチャンクを変えた後の散布の表示内容を渡した。
    表示内容を受けた(散布の表示内容),
}

impl M不変Data for 散布のパネルの変更 {}
impl MValueObject for 散布のパネルの変更 {}
