//! 要求の受け手が Web の要求1つを処理した結果。返事を返すチャンネル(oneshot)へ送ることと、変更の通知を broadcast へ送ることは、受け手の外のイベントループの側が行う。受け手が tokio を知らないためである。

use blitz_design::{MValueObject, M不変Data};

use crate::{Webの返事, 編集ファイルの変更の通知};

/// 要求を受けた結果とは、Web の要求1つへの返事と、その要求が編集ファイルを開いたか作ったか変えたか保存したときの変更の通知の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 要求を受けた結果 {
    返事: Webの返事,
    通知: Option<編集ファイルの変更の通知>,
}

impl M不変Data for 要求を受けた結果 {}
impl MValueObject for 要求を受けた結果 {}

impl 要求を受けた結果 {
    pub(crate) fn new(返事: Webの返事, 通知: Option<編集ファイルの変更の通知>) -> Self {
        Self { 返事, 通知 }
    }

    /// 要求への返事。
    pub fn 返事(&self) -> &Webの返事 {
        &self.返事
    }

    /// 変更の通知。読むだけの要求と、何も変えなかった要求では無い。
    pub fn 通知(&self) -> Option<&編集ファイルの変更の通知> {
        self.通知.as_ref()
    }

    /// 返事を取り出す。通知は先に `通知` で読んでおく。
    pub fn into返事(self) -> Webの返事 {
        self.返事
    }
}
