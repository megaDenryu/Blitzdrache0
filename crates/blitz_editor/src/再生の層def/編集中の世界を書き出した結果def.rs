//! @explain 編集中の世界の書き出しResult: 再生を始める前の手順の5つ目(編集中の世界を書き出す)の結果。
use blitz_design::{MResult, MValueObject, M不変Data};

/// @explain @contract 編集中の世界の書き出しResultとは、再生を始める前の手順の5つ目が、続けてよい(書き出して焼いた世界を、再生の層が再生中の再ベイクの材料とともに持った)か、書き出せずにやめるか、シーンのファイルを取り出せなかったかのことである。書き出せずにやめるとき、お知らせ欄とエラーの全文は、再生の層が出し済みである(説明書「11.9」)。シーンのファイルを取り出せなかったときは、再生の層が何も知らせないので、手順が案内を出す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 編集中の世界の書き出しResult {
    /// @explain 続ける。編集中の世界を書き出して焼いた。
    続ける,
    /// @explain @contract やめる。編集中の世界を書き出せなかった。手順は、残りの手順を行わずに再生を始めない。
    やめる,
    /// @explain @contract シーンのファイルを取り出せなかった。再生の層は書き出していない。手順が、手順の3つ目と同じ案内で断る。
    シーンのファイルを開いていない,
}
impl M不変Data for 編集中の世界の書き出しResult {}
impl MValueObject for 編集中の世界の書き出しResult {}
impl MResult for 編集中の世界の書き出しResult {}
