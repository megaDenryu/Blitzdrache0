//! 参照の候補: 参照の欄の選び箱に出す、結べるゲームオブジェクト1つ。結ぶ先の識別子と、選び箱に出す文字を持つ。
//! 同じ名前のゲームオブジェクトを見分けられるように、文字は、根の子から数えた親子の経路(「部屋 / 左の壁 / 扉」)にする。経路まで同じゲームオブジェクトが同じ型の候補の中に複数あるときは、番号を添える。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8と判断11。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクトの木, ゲームオブジェクトの識別子};

/// 参照の候補とは、参照の欄に結べるゲームオブジェクト1つの識別子と、選び箱に出す文字の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 参照の候補 {
    先: ゲームオブジェクトの識別子,
    表示: String,
}

impl M不変Data for 参照の候補 {}
impl MValueObject for 参照の候補 {}

impl 参照の候補 {
    /// 木のゲームオブジェクトから、経路を文字にした候補を作る。木に無いゲームオブジェクトなら無い。根の子から数えた経路で書き、根自身のときだけ根の名前を書く。
    pub(super) fn from木とゲームオブジェクト(木: &ゲームオブジェクトの木, 先: ゲームオブジェクトの識別子) -> Option<Self> {
        木.findゲームオブジェクト(先)?;
        let mut 名前list: Vec<&str> = std::iter::successors(Some(先), |&現在| 木.find親(現在))
            .filter(|&識別子| 識別子 == 先 || 識別子 != ゲームオブジェクトの識別子::根)
            .filter_map(|識別子| 木.findゲームオブジェクト(識別子))
            .map(|ゲームオブジェクト| ゲームオブジェクト.名前().文字列())
            .collect();
        名前list.reverse();
        Some(Self { 先, 表示: 名前list.join(" / ") })
    }

    /// 番号を添えた候補。経路まで同じ候補を見分けるために使う。
    #[must_use]
    pub(super) fn with番号を添えた値(&self) -> Self {
        Self {
            表示: format!("{}(番号{})", self.表示, self.先.番号()),
            ..self.clone()
        }
    }

    /// 結ぶ先のゲームオブジェクトの識別子。
    pub(super) fn 先(&self) -> ゲームオブジェクトの識別子 {
        self.先
    }

    /// 選び箱に出す文字。
    pub(super) fn 表示(&self) -> &str {
        &self.表示
    }
}
