//! ネイティブの保存Result: 再生前の保存が成功したかを、保存の入口から返す値。

use blitz_chunk_editing_core::世界のファイルのreadError;
use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_editor_view::ファイルの操作Result;

/// ネイティブの保存Resultとは、再生を始める前に保存を求めたネイティブの世界のファイルが、保存できたか(保存するファイルが無かったときを含む)、保存できなかった(理由はお知らせ欄へ出し済み)かのことである。再生を始める手順を続けてよいのは、保存できたときだけである。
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
    /// 保存を求めた世界のファイルの操作Resultから作る。保存した・元の場所に作り直した・何も変えなかった(保存するファイルが無い)なら保存できた、失敗したなら保存できなかった。保存は、外の書き換えのために断られても、聞かずに失敗の結果で返すので、ファイルを開いた・ファイルを閉じたは返らない。返ったら、保存の入口が約束を破ったバグであり、panic する。
    pub(crate) fn fromファイルの操作result(結果: &ファイルの操作Result<世界のファイルのreadError>) -> Self {
        match 結果 {
            ファイルの操作Result::保存した | ファイルの操作Result::元の場所に作り直した | ファイルの操作Result::何も変えなかった => Self::保存できた,
            ファイルの操作Result::失敗した(_) => Self::保存できなかった,
            ファイルの操作Result::元の場所に作り直してから続けた { 続けた結果, .. } => Self::fromファイルの操作result(続けた結果),
            ファイルの操作Result::ファイルを開いた | ファイルの操作Result::ファイルを閉じた => panic!("世界のファイルの保存は、ファイルを開いたか閉じたかの結果を返さない約束である"),
        }
    }
}
