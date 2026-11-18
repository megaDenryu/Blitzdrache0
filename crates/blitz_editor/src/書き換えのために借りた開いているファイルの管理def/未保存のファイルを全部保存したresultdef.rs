//! 未保存のファイルを全部保存したResult: 保存していない編集中のファイルを全部保存したときの、保存できなかった失敗の並びと、保存できた後に自動保存を合わせられなかった失敗の並びの組。
//! 2つを分けるのは、閉じる前と再生を始める前の問いが、保存できなかったときだけ進まずに止まるためである。自動保存の失敗は、保存先へは書けた後の失敗であり、変更を失わないので、知らせるだけで進む(説明書「6.2 保存していない変更の確認」「11.8 保存していない変更」)。

use blitz_design::{MResult, MValueObject, M不変Data};

use crate::お知らせ欄へ出す失敗def::お知らせ欄へ出す失敗;

/// 未保存のファイルを全部保存したResultとは、全部保存したときの、保存できなかった編集中のファイルごとの失敗の並びと、保存できた後に自動保存を合わせられなかった失敗の並びの組のことである。
#[must_use]
#[derive(Debug, Clone, Default)]
pub(crate) struct 未保存のファイルを全部保存したResult {
    保存の失敗list: Vec<お知らせ欄へ出す失敗>,     // 保存先へ書けなかった編集中のファイルごとの失敗
    自動保存の失敗list: Vec<お知らせ欄へ出す失敗>, // 保存できた後に自動保存を合わせられなかった失敗
}

impl M不変Data for 未保存のファイルを全部保存したResult {}
impl MValueObject for 未保存のファイルを全部保存したResult {}
impl MResult for 未保存のファイルを全部保存したResult {}

impl 未保存のファイルを全部保存したResult {
    /// 保存できなかった失敗の並びと、自動保存の失敗の並びから作る。
    pub(crate) fn from保存の失敗と自動保存の失敗(保存の失敗list: Vec<お知らせ欄へ出す失敗>, 自動保存の失敗list: Vec<お知らせ欄へ出す失敗>) -> Self {
        Self {
            保存の失敗list, 自動保存の失敗list
        }
    }

    /// この結果の後ろに、後から保存した結果を連ねた結果を返す。
    pub(crate) fn 後ろへ連ねる(self, 後: Self) -> Self {
        Self {
            保存の失敗list: self.保存の失敗list.into_iter().chain(後.保存の失敗list).collect(),
            自動保存の失敗list: self.自動保存の失敗list.into_iter().chain(後.自動保存の失敗list).collect(),
        }
    }

    /// 全部を保存先へ書けたか。自動保存の失敗は数えない。
    pub(crate) fn 全部保存できたか(&self) -> bool {
        self.保存の失敗list.is_empty()
    }

    /// お知らせ欄へ出す失敗を、保存できなかった失敗、自動保存の失敗の順に並べて返す。
    pub(crate) fn intoお知らせ欄へ出す失敗list(self) -> Vec<お知らせ欄へ出す失敗> {
        self.保存の失敗list.into_iter().chain(self.自動保存の失敗list).collect()
    }
}
