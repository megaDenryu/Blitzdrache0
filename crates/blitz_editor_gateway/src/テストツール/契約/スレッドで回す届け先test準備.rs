//! @explain @coupled スレッドで回す届け先の準備。イベントループの代わりに、1本のスレッドがチャンネルから届いた要求を順に要求の受け手へ渡し、受け手が返した変更の通知を broadcast へ送ってから、返事を返事の送信側へ返す。
//! 層6のイベントループ(`EventLoopProxy` で届け先を実装する側。`要求を受けて返す係`)が受け手の外で持つ数行と同じことをする。要求の受け手は web_core のものをそのまま回す。

use std::sync::mpsc;
use std::thread;

use blitz_editor_core::開いているファイルの管理;
use blitz_editor_web_core::{変更の通知, 要求の受け手};
use tokio::sync::broadcast;

use crate::{届ける要求, 要求の届け先, 要求の届け先が閉じたError, 要求の返事};

/// @explain スレッドで回す届け先。届け先を捨てるとチャンネルが閉じ、スレッドは終わる。
pub(crate) struct スレッドで回す届け先 {
    送信側: mpsc::Sender<届ける要求>,
}

impl スレッドで回す届け先 {
    /// @explain @purpose 要求の受け手と、その受け手へ要求ごとに貸す開いているファイルの管理を持って回すスレッドを始める。製品では開いているファイルの管理の持ち主はイベントループの側であり、このスレッドが代わりをする。
    pub(crate) fn new(受け手: 要求の受け手, 開いているファイルの管理: 開いているファイルの管理, 通知: broadcast::Sender<変更の通知>) -> Self {
        let (送信側, 受信側) = mpsc::channel();
        thread::spawn(move || 要求を順に受ける(受け手, 開いているファイルの管理, 受信側, 通知));
        Self { 送信側 }
    }
}

impl 要求の届け先 for スレッドで回す届け先 {
    fn try_届ける(&self, 要求: 届ける要求) -> Result<(), 要求の届け先が閉じたError> {
        self.送信側.send(要求).map_err(|_| 要求の届け先が閉じたError)
    }
}

// @explain @contract @purpose 返事の送信側が閉じていれば(ゲートウェイが待つのをやめていれば)、受け手へ渡さずに捨てる(`要求の届け先` の約束)。
// 通知を返事より先に送る。返事を受けたブラウザが、その変更の通知を取りこぼさないためである。購読者がいないときの送りの失敗は無視する。
fn 要求を順に受ける(受け手: 要求の受け手, mut 開いているファイルの管理: 開いているファイルの管理, 受信側: mpsc::Receiver<届ける要求>, 通知: broadcast::Sender<変更の通知>) {
    for 届いた in 受信側 {
        let (要求, 返事の送信側) = 届いた.into分解();
        if 返事の送信側.is_closed() {
            continue;
        }
        let 返事: 要求の返事 = 受け手.try_受ける(&mut 開いているファイルの管理, 要求).map(|結果| {
            if let Some(配る通知) = 結果.配る通知() {
                let _ = 通知.send(配る通知.clone());
            }
            結果.into返事()
        });
        let _ = 返事の送信側.send(返事);
    }
}
