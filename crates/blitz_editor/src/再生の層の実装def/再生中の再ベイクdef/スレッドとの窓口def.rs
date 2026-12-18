//! @explain @contract @see スレッドとの窓口: 主スレッドの側が持つ、再ベイクのスレッドとの2つのチャンネル端(結果の受け口・扱い終えたと知らせる送り口)と、スレッドの完了待ち(`JoinHandle`)の組。
//! 結果の受け口を捨て、知らせる送り口を捨てることが、スレッドへの「終わるよう知らせる」である(スレッドは、知らせの受け口が切れたことで終わる)。捨てただけではスレッドの終わりを待たないので、止める流れは `止めて待つ` で終わりを待つ。
//! 再ベイクのスレッドが書き出しのコマンドの外で panic して終わったときは、結果の受け口が切れたことで主スレッドが知る(`try_受け取る` が失敗を返す)。
//! 参照: `_doc/設計/エディターの再生中の人物の反映の実装の設計.md` の判断D3・D10と5.1の8。

use std::any::Any;
use std::sync::mpsc::{self, Receiver, RecvError, Sender, TryRecvError};
use std::thread::JoinHandle;

use super::主スレッドからの知らせの受け口def::主スレッドからの知らせの受け口;
use super::主スレッドの知らせdef::主スレッドの知らせ;
use super::人物と声の見張りdef::人物と声の見張り;
use super::再ベイクのスレッド本体def::再ベイクのスレッド本体;
use super::再生中の再ベイク;
use super::試みを添えた結果def::試みを添えた結果;

const スレッドの名前: &str = "再生中の再ベイク";
const 文字列でない本文の代わりの文: &str = "本文が文字列でない異常停止だった";

/// @explain @purpose スレッドとの窓口とは、再ベイクのスレッドから結果を受け取る受け口と、扱い終えたと知らせる送り口と、スレッドの終わりを待つ `JoinHandle` の組のことである。スレッドを始めたときに作り、止めるときに使い切る。設計解釈マーカーを付けない。
pub(super) struct スレッドとの窓口 {
    結果の受け口: Receiver<試みを添えた結果>,
    扱い終えた知らせの送り口: Sender<主スレッドの知らせ>,
    スレッド: JoinHandle<()>,
}

impl スレッドとの窓口 {
    /// @explain 1回の再ベイクと見張りを持つスレッドを1本始める。始められなければ、その失敗を返す。
    pub(super) fn try_始める(再ベイク: 再生中の再ベイク, 見張り: 人物と声の見張り) -> std::io::Result<Self> {
        let (結果の送り口, 結果の受け口) = mpsc::channel();
        let (扱い終えた知らせの送り口, 知らせの受け口) = mpsc::channel();
        let 本体 = 再ベイクのスレッド本体::from再ベイクと見張りと送受信(再ベイク, 見張り, 結果の送り口, 主スレッドからの知らせの受け口::from受け口(知らせの受け口));
        let スレッド = std::thread::Builder::new().name(スレッドの名前.to_owned()).spawn(move || 本体.run())?;
        Ok(Self {
            結果の受け口,
            扱い終えた知らせの送り口,
            スレッド,
        })
    }

    /// @explain @contract 届いている結果を1つ受け取る。何も届いていなければ無い。スレッドが終わっていて、もう届かないなら失敗を返す。
    pub(super) fn try_受け取る(&self) -> Result<Option<試みを添えた結果>, RecvError> {
        match self.結果の受け口.try_recv() {
            Ok(結果) => Ok(Some(結果)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(RecvError),
        }
    }

    /// @explain @purpose 受け取った結果を扱い終えたと、反映できたかを載せて、スレッドへ知らせる。スレッドが終わっていて知らせられなくても、主スレッドの次の受け取りが終わりを知るので、ログだけに書く。
    pub(super) fn 扱い終えたと知らせる(&self, 知らせ: 主スレッドの知らせ) {
        if self.扱い終えた知らせの送り口.send(知らせ).is_err() {
            log::warn!("[blitz_editor] 再ベイクのスレッドへ、結果を扱い終えたと知らせられなかった(スレッドは終わっている)");
        }
    }

    /// @explain 結果の受け口と知らせる送り口を捨て、スレッドが終わるのを待つ。ベイクしている途中なら、そのベイクが終わるまで待つ。届いていた結果は捨てる。スレッドが panic で終わっていたなら、その本文を返す。
    pub(super) fn 止めて待つ(self) -> Option<String> {
        let Self {
            結果の受け口,
            扱い終えた知らせの送り口,
            スレッド,
        } = self;
        drop(結果の受け口);
        drop(扱い終えた知らせの送り口);
        スレッド.join().err().map(Self::into本文)
    }

    // @explain スレッドの panic の値から、本文の文字列を取り出す。文字列でなければ決まった文を返す。
    fn into本文(原因: Box<dyn Any + Send>) -> String {
        if let Some(本文) = 原因.downcast_ref::<&str>() {
            return (*本文).to_string();
        }
        if let Some(本文) = 原因.downcast_ref::<String>() {
            return 本文.clone();
        }
        文字列でない本文の代わりの文.to_string()
    }
}
