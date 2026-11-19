//! ネイティブの保存Result: 再生前の保存が成功したかを、保存の入口から返す値。

use blitz_chunk_editing_core::世界のファイルのreadError;
use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_editor_view::ファイルの操作Result;

/// ネイティブの保存Resultとは、再生を始める前に保存を求めたネイティブの世界のファイルが、保存できたか(保存する必要が無かったときを含む)、保存できなかった(理由はお知らせ欄へ出し済み)かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ネイティブの保存Result {
    /// 保存できたか、保存するファイルが無かった。
    保存できた,
    /// 保存できなかった。未保存の印は残り、理由はお知らせ欄へ出した。
    保存できなかった,
}
impl M不変Data for ネイティブの保存Result {}
impl MValueObject for ネイティブの保存Result {}
impl MResult for ネイティブの保存Result {}

impl ネイティブの保存Result {
    /// 保存を求めた世界のファイルの操作Resultから作る。失敗したなら保存できなかった、ほかの結果(保存した・何も変えなかった)なら保存できた。
    pub(crate) fn fromファイルの操作result(結果: &ファイルの操作Result<世界のファイルのreadError>) -> Self {
        if matches!(結果, ファイルの操作Result::失敗した(_)) {
            Self::保存できなかった
        } else {
            Self::保存できた
        }
    }
}
