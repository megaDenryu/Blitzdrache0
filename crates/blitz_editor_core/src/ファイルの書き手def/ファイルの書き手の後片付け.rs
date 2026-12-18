//! @explain @purpose ファイルの書き手の破棄のときに、待っている仕事を書き終えてから書き手のスレッドを終了させ、終了を待つ(トレイト実装の分離)。
//!
//! 書き手の結果と失敗は返す先が無いので捨てる。書き手が異常終了していたら、UI のスレッドがすでに panic している最中でなければ、同じ panic を起こす。

use super::{ファイルの書き手, 書き手のスレッド};

impl<書き換え> Drop for ファイルの書き手<書き換え> {
    fn drop(&mut self) {
        let 書き手のスレッド::起こした(スレッド) = std::mem::replace(&mut self.スレッド, 書き手のスレッド::起こしていない) else {
            return;
        };
        self.共有状態.受け渡し口().停止を指示する();
        if let Err(異常終了の中身) = スレッド.join()
            && !std::thread::panicking()
        {
            std::panic::resume_unwind(異常終了の中身);
        }
    }
}
