//! @explain イベントループへ届ける要求。要求と、返事を1回だけ返すチャンネルの送信側の組。

use blitz_editor_web_core::{Webの要求, Webの返事, 要求の処理Error};
use tokio::sync::oneshot;

/// @explain @purpose 要求の返事とは、要求の受け手がWebの要求1つへ返した、返事か失敗のことである。変更の通知はイベントループの側が broadcast へ送るため、ここには含まない。
pub type 要求の返事 = Result<Webの返事, 要求の処理Error>;

/// @proof 届ける要求とは、ゲートウェイがイベントループへ届けるWebの要求と、その返事を1回だけ返すチャンネル(tokio の oneshot)の送信側の組のことである。
#[derive(Debug)]
pub struct 届ける要求 {
    要求: Webの要求,
    返事の送信側: oneshot::Sender<要求の返事>,
}

impl 届ける要求 {
    pub fn new(要求: Webの要求, 返事の送信側: oneshot::Sender<要求の返事>) -> Self {
        Self { 要求, 返事の送信側 }
    }

    /// @explain Webの要求と返事の送信側へ分ける。イベントループの側が、要求を受け手へ渡し、返事を送信側へ送る。
    pub fn into分解(self) -> (Webの要求, oneshot::Sender<要求の返事>) {
        (self.要求, self.返事の送信側)
    }
}
