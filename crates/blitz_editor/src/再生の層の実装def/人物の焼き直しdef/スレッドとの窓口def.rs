//! スレッドとの窓口: 主スレッド側が持つ、焼き直しスレッドとの送受信チャンネル(結果の受信側・扱い終えた知らせの送信側)と、スレッドの終了を待つ `JoinHandle` の組。
//! 結果の受信側を捨て、知らせの送信側を捨てることが、スレッドへの「終わるよう知らせる」である(スレッドは、知らせの送信側が捨てられて接続が切れたことで終わる)。捨てただけではスレッドの終了を待たないので、止める流れは `止めて待つ` で終了を待つ。
//! 焼き直しのスレッドが書き出しのコマンドの外で panic して終わったときは、結果の送信側が捨てられて接続が切れたことで主スレッドが知る(`try_受け取る` が失敗を返す)。
//! 参照: `_doc/設計/エディターの再生中の人物の反映の実装の設計.md` の判断D3・D10と5.1の8。

use std::any::Any;
use std::sync::mpsc::{self, Receiver, RecvError, Sender, TryRecvError};
use std::thread::JoinHandle;

use super::主スレッドからの知らせの受信側def::主スレッドからの知らせの受信側;
use super::主スレッドの知らせdef::主スレッドの知らせ;
use super::人物の焼き直し;
use super::人物の見張り;
use super::焼き直しのスレッドの本体def::焼き直しのスレッドの本体;
use super::試みを添えた結果def::試みを添えた結果;

const スレッドの名前: &str = "人物の焼き直し";
const 文字列でない本文の代わりの文: &str = "本文が文字列でない異常停止だった";

/// スレッドとの窓口とは、焼き直しのスレッドから結果を受ける受信チャンネルと、扱い終えたと知らせる送信チャンネルと、スレッドの終了を待つ `JoinHandle` の組のことである。スレッドを始めたときに作り、止めるときに使い切る。設計解釈マーカーを付けない。
pub(super) struct スレッドとの窓口 {
    結果の受信側: Receiver<試みを添えた結果>,
    扱い終えた知らせの送信側: Sender<主スレッドの知らせ>,
    スレッド: JoinHandle<()>,
}

impl スレッドとの窓口 {
    /// 1回の焼き直しと見張りを持つスレッドを1本始める。始められなければ、その失敗を返す。
    pub(super) fn try_始める(焼き直し: 人物の焼き直し, 見張り: 人物の見張り) -> std::io::Result<Self> {
        let (結果の送信側, 結果の受信側) = mpsc::channel();
        let (扱い終えた知らせの送信側, 知らせの受信側) = mpsc::channel();
        let 本体 = 焼き直しのスレッドの本体::from焼き直しと見張りと送受信(焼き直し, 見張り, 結果の送信側, 主スレッドからの知らせの受信側::from受信側(知らせの受信側));
        let スレッド = std::thread::Builder::new().name(スレッドの名前.to_owned()).spawn(move || 本体.走る())?;
        Ok(Self {
            結果の受信側,
            扱い終えた知らせの送信側,
            スレッド,
        })
    }

    /// 届いている結果を1つ受け取る。何も届いていなければ `Ok(None)` を返す。スレッドが終わっていて、もう届かないなら失敗を返す。
    pub(super) fn try_受け取る(&self) -> Result<Option<試みを添えた結果>, RecvError> {
        match self.結果の受信側.try_recv() {
            Ok(結果) => Ok(Some(結果)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(RecvError),
        }
    }

    /// 受け取った結果を扱い終えたと、反映できたかを載せて、スレッドへ知らせる。スレッドが終わっていて知らせられなくても、主スレッドの次の受け取りが終わりを知るので、ログだけに書く。
    pub(super) fn 扱い終えたと知らせる(&self, 知らせ: 主スレッドの知らせ) {
        if self.扱い終えた知らせの送信側.send(知らせ).is_err() {
            log::warn!("[blitz_editor] 焼き直しのスレッドへ、結果を扱い終えたと知らせられなかった(スレッドは終わっている)");
        }
    }

    /// 結果の受信側と知らせの送信側を捨て、スレッドが終わるのを待つ。焼いている途中なら、その焼きが終わるまで待つ。届いていた結果は捨てる。スレッドが panic で終わっていたなら、その本文を返す。
    pub(super) fn 止めて待つ(self) -> Option<String> {
        let Self {
            結果の受信側,
            扱い終えた知らせの送信側,
            スレッド,
        } = self;
        drop(結果の受信側);
        drop(扱い終えた知らせの送信側);
        スレッド.join().err().map(Self::to本文)
    }

    // スレッドの panic の運び物から、本文の文字列を取り出す。文字列でなければ決まった文を返す。
    fn to本文(原因: Box<dyn Any + Send>) -> String {
        if let Some(本文) = 原因.downcast_ref::<&str>() {
            return (*本文).to_string();
        }
        if let Some(本文) = 原因.downcast_ref::<String>() {
            return 本文.clone();
        }
        文字列でない本文の代わりの文.to_string()
    }
}
