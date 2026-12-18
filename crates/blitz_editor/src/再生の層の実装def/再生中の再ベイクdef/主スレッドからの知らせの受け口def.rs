//! @explain @purpose @contract @see 主スレッドからの知らせの受け口: 再ベイクのスレッドが持つ、主スレッドからの知らせの受け口。次の3つに使う。(1) 時間を待つ(見張りの間隔と、やり直しの間隔を刻む)。(2) 結果を渡した後に、扱い終えたと知らされるのを待つ。(3) 主スレッドが送り口を捨てた(止める流れ)ことを知る。
//! 送る側が相手を待つ形にしないので、止める流れの待ちと互いに待って止まらない。送り口が捨てられたら、待ちはすぐ終わる。
//! 参照: `_doc/設計/エディターの再生中の人物の反映の実装の設計.md` の判断D2・D3・D10。

use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::time::Duration;

use super::主スレッドの知らせdef::主スレッドの知らせ;

/// @explain @contract 主スレッドからの知らせの受け口とは、主スレッドが扱い終えたと知らせる値の受け口のことである。主スレッドが送り口を捨てたときが、スレッドの終わりの合図である。
pub(super) struct 主スレッドからの知らせの受け口(Receiver<主スレッドの知らせ>);

impl 主スレッドからの知らせの受け口 {
    pub(super) fn from受け口(受け口: Receiver<主スレッドの知らせ>) -> Self {
        Self(受け口)
    }

    /// @explain 主スレッドが送り口を捨てて、止められたか。待たずに答える。
    pub(in crate::再生の層の実装def) fn 止められたか(&self) -> bool {
        matches!(self.0.try_recv(), Err(TryRecvError::Disconnected))
    }

    /// @explain 時間が切れるまで待つ。時間が切れるか、知らせが届いたなら続ける。送り口が捨てられていたなら続けない。
    pub(super) fn 待ってから続けるか(&self, 時間: Duration) -> bool {
        match self.0.recv_timeout(時間) {
            Ok(_) | Err(RecvTimeoutError::Timeout) => true,
            Err(RecvTimeoutError::Disconnected) => false,
        }
    }

    /// @explain 扱い終えたと知らされるまで待つ。送り口が捨てられたなら、知らせは無い。
    pub(super) fn 扱い終えた知らせを待つ(&self) -> Option<主スレッドの知らせ> {
        self.0.recv().ok()
    }
}
