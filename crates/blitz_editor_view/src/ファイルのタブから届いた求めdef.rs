//! @explain @contract ファイルのタブから届いた求め: 層4のファイルのタブの領域が、描画の中で受けて層6へ渡す、利用者のタブの操作。タブを押したか「×」を押した求め(`ファイルのタブの求め`)と、Ctrl+Tab と Ctrl+Shift+Tab でタブを替える求めがある。
//! 後ろの2つは、どのタブかを持たない。選んでいるタブの並びの次と前は、並びを知る層6が決める(判断 F1・F2)。
use blitz_design::{MValueObject, M不変Data};

use crate::ファイルのタブの求め;

/// @explain ファイルのタブから届いた求めとは、利用者がタブを押すか「×」を押した求めか、Ctrl+Tab か Ctrl+Shift+Tab で選んでいるタブを並びの次か前へ替えようとした求めのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ファイルのタブから届いた求め {
    /// @explain タブか「×」を押した。
    押した(ファイルのタブの求め),
    /// @explain Ctrl+Tab を押した。選んでいるタブを並びの次へ替える。
    次のタブへ替える,
    /// @explain Ctrl+Shift+Tab を押した。選んでいるタブを並びの前へ替える。
    前のタブへ替える,
}
impl M不変Data for ファイルのタブから届いた求め {}
impl MValueObject for ファイルのタブから届いた求め {}
