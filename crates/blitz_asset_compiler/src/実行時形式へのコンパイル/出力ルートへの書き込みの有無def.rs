//! @explain @contract @purpose @see 出力ルートへの書き込みの有無: 1回の焼きが出力ルートの中身を1つでも書いたか消したかを覚える型。
//! 失敗した焼きの後始末は、この値が書いたと答えたときだけ出力ルートの直下を全部消す。何かを書く前の検査で落ちた焼きは、前回の焼き上がりに触らずに終える。
//! チャンクの焼きは並列に走り、各チャンクが`対象1件の書き出し係`を通して共有の参照から知らせるため、中身を原子的な真偽で持つ。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「出力ルート」

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Default)]
pub(crate) struct 出力ルートへの書き込みの有無 {
    書いたか: AtomicBool,
}

impl 出力ルートへの書き込みの有無 {
    /// @purpose 出力ルートの中身を書いたか消したことを知らせる。並列のチャンクの焼きからも呼ぶため `&self` で受ける。
    pub(crate) fn 書いたことを知らせる(&self) {
        // @contract 注意: 読むのは並列の焼きがすべて戻った後だけであり、ほかのデータとの順序を保証する必要がないため Relaxed でよい。
        self.書いたか.store(true, Ordering::Relaxed);
    }

    pub(crate) fn 書いたか(&self) -> bool {
        self.書いたか.load(Ordering::Relaxed)
    }
}
