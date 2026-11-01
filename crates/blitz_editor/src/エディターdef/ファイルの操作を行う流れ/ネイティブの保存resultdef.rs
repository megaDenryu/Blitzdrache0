//! ネイティブの保存Result: 再生前の保存が成功したかを、保存の入口から返す値。

use blitz_design::{MResult, MValueObject, M不変Data};

/// ネイティブの保存Resultとは、再生を始める前に保存を求めたネイティブの世界のファイルが、保存できたか(保存する必要が無かったときを含む)、保存できなかった(理由は帯へ出し済み)かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ネイティブの保存Result {
    /// 保存できたか、保存するファイルが無かった。
    保存できた,
    /// 保存できなかった。未保存の印は残り、理由は帯へ出した。
    保存できなかった,
}
impl M不変Data for ネイティブの保存Result {}
impl MValueObject for ネイティブの保存Result {}
impl MResult for ネイティブの保存Result {}
