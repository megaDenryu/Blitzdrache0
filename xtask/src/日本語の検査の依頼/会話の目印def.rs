//! 会話の目印: agy に渡す依頼文の先頭に付ける、呼び出しごとに一意の文字列。呼び出しの前後で増えた会話の記録のうち、目印を含むものがこの呼び出しが作った会話である。
//!
//! 並行して別の検査が agy を呼んでいても、増えた会話のどれが自分のものかを取り違えないために使う(`~/.claude/scripts/agy-print.sh` と同じ特定のしかた)。
//! 目印は `<<` と `>>` で挟んで依頼文に付ける。挟んで探すのは、ある目印が別の目印の前半と同じ並びのときに、後者の会話を前者のものと取り違えないためである。

use std::time::{SystemTime, UNIX_EPOCH};

use super::会話のiddef::会話のid;
use super::会話の記録def::会話の記録;

const 目印の頭: &str = "JAPANESE-CHECK-NONCE";

/// 依頼文の先頭に付ける、呼び出しごとに一意の文字列。
pub(crate) struct 会話の目印(String);

impl 会話の目印 {
    /// 時刻(UNIX 時刻からのナノ秒)とプロセス番号から作る。
    pub(crate) fn new(時刻のナノ秒: u128, プロセス番号: u32) -> Self {
        Self(format!("{目印の頭}-{時刻のナノ秒}-{プロセス番号}"))
    }

    /// 今の時刻とこのプロセスの番号から作る。時計が UNIX 時刻より前を指していて時刻を読めなければ、時刻を0として作る。
    pub(crate) fn from現在() -> Self {
        let ナノ秒 = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |経過| 経過.as_nanos());
        Self::new(ナノ秒, std::process::id())
    }

    /// 依頼文の先頭に目印を付けた全文。
    pub(crate) fn 依頼文の先頭へ付ける(&self, 依頼文の本文: &str) -> String {
        format!("{}\n{依頼文の本文}", self.挟んだ表記())
    }

    /// 会話の記録のうち、この目印を含む最初のものの会話。
    pub(crate) fn find会話(&self, 記録一覧: &[会話の記録]) -> Option<会話のid> {
        let 表記 = self.挟んだ表記();
        記録一覧.iter().find(|記録| 記録.本文().contains(&表記)).map(|記録| 記録.会話().clone())
    }

    fn 挟んだ表記(&self) -> String {
        format!("<<{}>>", self.0)
    }
}
