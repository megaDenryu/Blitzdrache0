//! @explain 出来事の振り分けResult: 再生の層がウインドウの出来事を1つ見て、ゲームへ渡したか、エディターへ渡すか、再生を止めたかの答え。
use blitz_design::{MResult, MValueObject, M不変Data};

use super::再生の停止の答え;

/// @explain 出来事の振り分けResultとは、ウインドウの出来事が、ゲームへ渡されて egui にもエディターにも渡さないか、エディターへ渡すか、再生を止める求め(受け取っているあいだの Ctrl+P)で egui にもエディターにも渡さないかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 出来事の振り分けResult {
    /// @explain ゲームへ渡した。egui にもエディターにも渡さない。
    ゲームへ渡した,
    /// @explain エディターへ渡す。今までどおり egui へ渡して、エディターの出来事として扱う。
    エディターへ渡す,
    /// @explain 再生を止めた(受け取っているあいだの Ctrl+P)。egui にもエディターにも渡さない。エディターは共通の入口で編集の表示を戻す。
    止めた,
}
impl M不変Data for 出来事の振り分けResult {}
impl MValueObject for 出来事の振り分けResult {}
impl MResult for 出来事の振り分けResult {}

impl 出来事の振り分けResult {
    /// @explain @purpose この振り分けで再生を止めたかの答え。呼び出し側が選択肢を手で写さずに、共通の入口へ渡す答え(`再生の停止の答え`)を得る。
    pub(crate) fn 停止の答え(&self) -> 再生の停止の答え {
        match self {
            Self::止めた => 再生の停止の答え::止めた,
            Self::ゲームへ渡した | Self::エディターへ渡す => 再生の停止の答え::止めていない,
        }
    }
}
