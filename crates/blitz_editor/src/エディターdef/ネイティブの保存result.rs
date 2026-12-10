//! ネイティブの保存Result: 再生前の保存が成功したかを、保存の入口から返す値。

use blitz_chunk_editing_core::世界のファイルのreadError;
use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_editor_view::ファイルの操作Result;

/// ネイティブの保存Resultとは、再生を始める前に保存を求めたネイティブの世界のファイルが、保存できたか(保存するファイルが無かったときを含む)、保存できなかった(理由はお知らせ欄へ出し済み)か、保存せずにファイルが替わったか無くなったかのことである。再生を始める手順を続けてよいのは、保存できたときだけである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ネイティブの保存Result {
    /// 保存できたか、保存するファイルが無かった。
    保存できた,
    /// 保存できなかった。未保存の印は残り、理由はお知らせ欄へ出した。
    保存できなかった,
    /// 保存しないまま、開いているファイルが替わったか無くなった。断られた保存の選び直しで読み直すを選んだときがこれに当たり、保存していない変更は捨てられている。
    保存せずにファイルが替わった,
}
impl M不変Data for ネイティブの保存Result {}
impl MValueObject for ネイティブの保存Result {}
impl MResult for ネイティブの保存Result {}

impl ネイティブの保存Result {
    /// 保存を求めた世界のファイルの操作Resultから作る。保存した・何も変えなかった(保存するファイルが無い)なら保存できた、失敗したなら保存できなかった、ファイルを開いた・ファイルを閉じた(保存せずに替わった)なら保存せずにファイルが替わった。
    pub(crate) fn fromファイルの操作result(結果: &ファイルの操作Result<世界のファイルのreadError>) -> Self {
        match 結果 {
            ファイルの操作Result::保存した | ファイルの操作Result::何も変えなかった => Self::保存できた,
            ファイルの操作Result::失敗した(_) => Self::保存できなかった,
            ファイルの操作Result::ファイルを開いた | ファイルの操作Result::ファイルを閉じた => Self::保存せずにファイルが替わった,
        }
    }
}
