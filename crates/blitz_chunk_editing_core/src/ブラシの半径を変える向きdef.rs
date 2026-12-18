//! @explain @see ブラシの半径を変える向き: キー `[` と `]` がブラシの半径を刻む向き。刻みの符号を数で運ばず、2つの選択肢で表す。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md` の、造成と地表ペイントの操作の表にあるブラシの大きさを変える行。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ブラシの半径を変える向き {
    /// @explain 刻みだけ小さくする(`[`)。
    小さくする,
    /// @explain 刻みだけ大きくする(`]`)。
    大きくする,
}

impl M不変Data for ブラシの半径を変える向き {}
impl MValueObject for ブラシの半径を変える向き {}
