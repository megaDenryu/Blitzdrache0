//! 受け取りの振り分けの答えResult: ゲームへの入力の受け取りがウインドウの出来事を1つ見て、ゲームへ渡したか、エディターへ渡すか、再生を止める求めにしたかの答え。
use blitz_design::{MResult, MValueObject, M不変Data};

/// 受け取りの振り分けの答えResultとは、ウインドウの出来事が、ゲームの入力層へ渡されたか、エディターへ渡すか、再生を止める求め(受け取っているあいだの Ctrl+P)かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::再生の層の実装def) enum 受け取りの振り分けの答えResult {
    /// ゲームの入力層へ渡した(読み捨てたものを含む)。egui にもエディターにも渡さない。
    ゲームへ渡した,
    /// エディターへ渡す。egui へ渡して、エディターの出来事として扱う。
    エディターへ渡す,
    /// 再生を止める求め。受け取っているあいだの Ctrl+P であり、egui にもエディターにも渡さない。止める流れは再生の層が行う。
    再生を止める求め,
}
impl M不変Data for 受け取りの振り分けの答えResult {}
impl MValueObject for 受け取りの振り分けの答えResult {}
impl MResult for 受け取りの振り分けの答えResult {}
