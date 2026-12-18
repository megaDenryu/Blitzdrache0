//! @explain 受け取りの振り分けResult: ゲームへの入力の受け取りがウインドウの出来事を1つ見て、ゲームへ渡したか、エディターへ渡すか、再生を止める求めにしたかの答え。
use blitz_design::{MResult, MValueObject, M不変Data};

use crate::再生の層def::出来事の振り分けResult;

/// @explain 受け取りの振り分けResultとは、ウインドウの出来事が、ゲームの入力層へ渡されたか、エディターへ渡すか、再生を止める求め(受け取っているあいだの Ctrl+P)かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::再生の層の実装def) enum 受け取りの振り分けResult {
    /// @explain ゲームの入力層へ渡した(読み捨てたものを含む)。egui にもエディターにも渡さない。
    ゲームへ渡した,
    /// @explain エディターへ渡す。egui へ渡して、エディターの出来事として扱う。
    エディターへ渡す,
    /// @explain 再生を止める求め。受け取っているあいだの Ctrl+P であり、egui にもエディターにも渡さない。止める流れは再生の層が行う。
    再生を止める求め,
}
impl M不変Data for 受け取りの振り分けResult {}
impl MValueObject for 受け取りの振り分けResult {}
impl MResult for 受け取りの振り分けResult {}

impl 受け取りの振り分けResult {
    /// @explain @contract 再生の層がエディターへ返す出来事の振り分けの答えにする。再生を止める求めは、再生の層が止める流れを行った後の「止めた」になる。
    pub(in crate::再生の層の実装def) fn to出来事の振り分け(&self) -> 出来事の振り分けResult {
        match self {
            Self::ゲームへ渡した => 出来事の振り分けResult::ゲームへ渡した,
            Self::エディターへ渡す => 出来事の振り分けResult::エディターへ渡す,
            Self::再生を止める求め => 出来事の振り分けResult::止めた,
        }
    }
}
