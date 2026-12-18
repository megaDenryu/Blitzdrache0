//! @explain @contract @see 声の命令: 主スレッドが音を出すスレッドへ渡す「この状態にせよ」の命令。後の命令が前の命令に勝つ(判断7)。

use blitz_audio::音の波形;
use blitz_design::M不変Data;

/// @explain @contract 声の命令とは、声の通り道を、この波形を頭から鳴らす状態にするか、無音の状態にするかの命令のことである。前の命令の結果に依らず、最後の命令だけで状態が決まる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum 声の命令 {
    鳴らす(音の波形),
    止める,
}

impl M不変Data for 声の命令 {}
