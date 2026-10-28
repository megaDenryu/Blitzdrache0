//! 置き場の下で見つけた自動保存のファイルの探した結果。戻せるものの並びと、戻せないと分かったものの並びと、読めずに飛ばした項目の数を持つ。層6が、戻せるものを問う画面に並べ、戻すか捨てるかを決める。

use blitz_design::{MValueObject, M不変Data};

use crate::自動保存の候補def::自動保存の候補;
use crate::{置き場からの相対パスの表記, 自動保存の失敗};

/// 自動保存の候補Listとは、置き場の下で見つけた自動保存のファイルのうち、元の保存先を開く道具が登録されていて戻せるものの並びと、見つけたが戻せないと分かったものの並びと、読めずに飛ばした項目の数の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 自動保存の候補List {
    候補list: Vec<自動保存の候補>,
    戻せなかったlist: Vec<自動保存の失敗>,
    読めずに飛ばした項目の数: usize,
}

impl M不変Data for 自動保存の候補List {}
impl MValueObject for 自動保存の候補List {}

impl 自動保存の候補List {
    pub(crate) fn new(候補list: Vec<自動保存の候補>, 戻せなかったlist: Vec<自動保存の失敗>, 読めずに飛ばした項目の数: usize) -> Self {
        Self {
            候補list,
            戻せなかったlist,
            読めずに飛ばした項目の数,
        }
    }

    pub(crate) fn iter候補(&self) -> impl Iterator<Item = &自動保存の候補> {
        self.候補list.iter()
    }

    /// 戻せる自動保存のファイルが無いか。戻せないものは数えない。
    pub fn 戻せるものが無いか(&self) -> bool {
        self.候補list.is_empty()
    }

    /// 戻せる自動保存のファイルの元の保存先を、置き場からの相対パスで並べる。確認の画面に並べる。
    pub fn iter戻せるものの保存先(&self) -> impl Iterator<Item = 置き場からの相対パスの表記> + '_ {
        self.候補list.iter().map(|候補| 候補.保存先().相対パス().to表記())
    }

    /// 見つけたが戻せないと分かったもの(元の保存先の拡張子に当たる道具が無い・元の保存先を置き場の下にできない)。自動保存のファイルは残す。
    pub fn 戻せなかったもの(&self) -> &[自動保存の失敗] {
        &self.戻せなかったlist
    }

    /// 読めずに飛ばしたディレクトリと、実体を確かめられなかったファイルの数。0 でなければ、見つかっていない自動保存のファイルがありうる。
    pub fn 読めずに飛ばした項目の数(&self) -> usize {
        self.読めずに飛ばした項目の数
    }

    /// 戻せるものの自動保存のファイルを全部消す。消せなかったものを並べて返す。戻せないものは消さない。
    pub fn 捨てる(self) -> Vec<自動保存の失敗> {
        self.候補list.iter().filter_map(|候補| 候補.try_自動保存のファイルを消す().err()).collect()
    }
}
