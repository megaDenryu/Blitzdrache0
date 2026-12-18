//! @explain @purpose 再生の開始Result: エディターが再生を始める入口(`try_再生を始める`)の結果。再生を始めたか、遊ぶ世界を作れなくて始められなかったか。
//! 編集の表示を戻せなかった失敗は、この型でなく入口の `Result` のエラーに載せる。エディターを終える失敗と、手順をやめるだけの結果を、型の外側と内側で分けるためである。
use blitz_design::{MResult, MValueObject, M不変Data};

/// @explain 再生の開始Resultとは、再生を始める入口が、遊ぶ世界を作って再生を始めたか、遊ぶ世界を作れずに始められなかったか(作る途中の失敗は戻し済みで、お知らせは再生の層が出し、エラーはログへ書き、編集の表示はエディターが戻した)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 再生の開始Result {
    /// @explain 再生を始めた。遊ぶ世界を作り、ゲームビューを開くか前に出した。
    始めた,
    /// @explain 遊ぶ世界を作れなかったので、再生を始められなかった。再生を始める前の手順をやめるだけでよい。
    始められなかった,
}
impl M不変Data for 再生の開始Result {}
impl MValueObject for 再生の開始Result {}
impl MResult for 再生の開始Result {}
