//! 出来事の振り分けResult: 再生の層がウインドウの出来事を1つ見て、ゲームへ渡したか、エディターへ渡すか、再生を止めたかの答え。
use blitz_design::{MResult, MValueObject, M不変Data};

/// 出来事の振り分けResultとは、ウインドウの出来事が、ゲームへ渡されて egui にもエディターにも渡さないか、エディターへ渡すか、再生を止める求め(受け取っているあいだの Ctrl+P)で egui にもエディターにも渡さないかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 出来事の振り分けResult {
    /// ゲームへ渡した。egui にもエディターにも渡さない。
    ゲームへ渡した,
    /// エディターへ渡す。今までどおり egui へ渡して、エディターの出来事として扱う。
    エディターへ渡す,
    /// 再生を止めた(受け取っているあいだの Ctrl+P)。egui にもエディターにも渡さない。エディターは止めた後に編集の表示を戻す。
    止めた,
}
impl M不変Data for 出来事の振り分けResult {}
impl MValueObject for 出来事の振り分けResult {}
impl MResult for 出来事の振り分けResult {}
