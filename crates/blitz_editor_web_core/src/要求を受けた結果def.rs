//! @explain @purpose 要求の受け手が Web の要求1つを処理した結果。返事を返すチャンネル(oneshot)へ送ることと、変更の通知を broadcast へ送ることは、受け手の外のイベントループの側が行う。受け手が tokio を知らないためである。

use blitz_design::{MValueObject, M不変Data};

use crate::{Webの返事, 編集ファイルの変更の通知, 自動保存Error, 自動保存ErrorList};

/// @explain 要求を受けた結果とは、Web の要求1つへの返事と、その要求が編集ファイルを開いたか作ったか変えたか保存したときの変更の通知と、その要求で自動保存のファイルを書けなかったか消せなかったことの組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 要求を受けた結果 {
    返事: Webの返事,
    通知: Option<(crate::変更の通知, 自動保存ErrorList)>,
}

impl M不変Data for 要求を受けた結果 {}
impl MValueObject for 要求を受けた結果 {}

impl 要求を受けた結果 {
    pub(crate) fn new(返事: Webの返事, 通知: Option<編集ファイルの変更の通知>) -> Self {
        Self {
            返事,
            通知: 通知.map(|通知| (crate::変更の通知::編集ファイルが変わった(通知), 自動保存ErrorList::default())),
        }
    }

    pub(crate) fn 変更した(返事: Webの返事, 通知: 編集ファイルの変更の通知, 自動保存の失敗: 自動保存ErrorList) -> Self {
        Self {
            返事,
            通知: Some((crate::変更の通知::編集ファイルが変わった(通知), 自動保存の失敗)),
        }
    }
    // @explain 編集ファイルを閉じたことか保存先の変更を、成功した返事と自動保存の失敗と組にする。
    pub(crate) fn 通知した(返事: Webの返事, 通知: crate::変更の通知, 失敗: 自動保存ErrorList) -> Self {
        Self { 返事, 通知: Some((通知, 失敗)) }
    }

    /// @explain 閉じたことと保存先の変更も含む、購読者へ配る通知。
    pub fn 配る通知(&self) -> Option<&crate::変更の通知> {
        self.通知.as_ref().map(|(通知, _)| 通知)
    }

    pub fn 返事(&self) -> &Webの返事 {
        &self.返事
    }

    /// @explain 中身か保存の状態の変更の通知。閉じることと保存先の変更も読むときは `配る通知` を使う。
    pub fn 通知(&self) -> Option<&編集ファイルの変更の通知> {
        match self.配る通知() {
            Some(crate::変更の通知::編集ファイルが変わった(通知)) => Some(通知),
            Some(crate::変更の通知::接続した { .. } | crate::変更の通知::編集ファイルを閉じた(_) | crate::変更の通知::保存先が替わった(_)) | None => None,
        }
    }

    /// @explain 自動保存のファイルを書けなかったか消せなかったことを、起きた順に読む。自動保存を使わない起動と、うまくいった要求では無い。
    pub fn iter自動保存の失敗(&self) -> impl Iterator<Item = &自動保存Error> {
        self.通知.iter().flat_map(|(_, 失敗)| 失敗.iter失敗())
    }

    /// @explain @contract 返事を取り出す。通知と自動保存の失敗は先に読んでおく。
    pub fn into返事(self) -> Webの返事 {
        self.返事
    }
}
