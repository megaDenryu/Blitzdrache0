//! @explain @rejected @coupled ブラシKindと、シフトキーの状態。パネルで選ぶブラシの種類と、押し当てるたびに読むシフトキーの状態から、1回の造成の種類が決まる。
//!
//! 削るは種類に入れない。削るは盛るブラシを選んだままシフトキーを押しているあいだの押し当てであり、ブラウザ版も同じく種類に持たない(説明書の「4.3 造成(地形のブラシ)」)。
//! 平すと水平にするは、シフトキーを押していても同じ押し当てになる。ブラウザ版はシフトキーで強さの符号を反転するが、この2つの押し当ては強さを使わないためである。

use blitz_design::{MValueObject, M不変Data};

/// @explain ブラシKindとは、パネルで選ぶ、盛る・平す・水平にするのどれで地面を変えるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ブラシKind {
    /// @explain シフトキーを押していなければ盛り、押していれば削る。
    盛る,
    /// @explain ブラシの範囲の平均の高さへ近づける。
    平す,
    /// @explain 押し当てた点の高さへ近づける。
    水平にする,
}

impl M不変Data for ブラシKind {}
impl MValueObject for ブラシKind {}

impl ブラシKind {
    /// @explain パネルに並べる順の全部の種類。
    pub const 全部: [Self; 3] = [Self::盛る, Self::平す, Self::水平にする];

    pub fn 表示名(self) -> &'static str {
        match self {
            Self::盛る => "盛る(シフトで削る)",
            Self::平す => "平す",
            Self::水平にする => "水平にする",
        }
    }
}

/// @explain シフトキーの状態とは、ブラシを動かしたときにシフトキーを押していたかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum シフトキーの状態 {
    /// @explain 押していた。盛るブラシは削る。
    押している,
    押していない,
}

impl M不変Data for シフトキーの状態 {}
impl MValueObject for シフトキーの状態 {}
