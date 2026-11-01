//! 再生の操作Result: 再生の層が再生の操作を1つ受けた結果として、エディターがすることを答える値。
use blitz_design::{MResult, MValueObject, M不変Data};

/// 再生の操作Resultとは、再生の層が再生の操作を受けて、エディターが続けてすること(何もしない・再生を始める求めを書き留める・止めた後に絵を描き直す)のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 再生の操作Result {
    /// エディターは何もしない。
    何も起きなかった,
    /// 再生していないときの「切り替える」。エディターは再生を始める求めを書き留め、イベントループの受け手が待機に入る前に取り出して、再生を始める前の手順を行う(今の終了の求めと同じ形)。
    再生を始める求めを書き留める,
    /// 再生中の「切り替える」で、再生の層が止める流れを行った。エディターは絵を描き直す。
    止めた,
}
impl M不変Data for 再生の操作Result {}
impl MValueObject for 再生の操作Result {}
impl MResult for 再生の操作Result {}
