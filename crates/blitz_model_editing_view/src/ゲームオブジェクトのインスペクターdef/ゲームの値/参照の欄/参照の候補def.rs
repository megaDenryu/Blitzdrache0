//! @explain @purpose @see 参照の候補: 参照の欄の選択欄に出す、結べるゲームオブジェクト1つ。結ぶ先の識別子と、選択欄に出す文字を持つ。
//! 同じ名前のゲームオブジェクトを見分けられるように、文字は、根の子から数えた親子の経路(「部屋 / 左の壁 / 扉」)にする。経路まで同じゲームオブジェクトが同じ型の候補の中に複数あるときは、選択欄での順番を添える。
//! 経路の文字の決め方(根の名前を書く場合と区切り)は、`from先と名前の経路` の1か所にある。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8と判断11。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクトの木, ゲームオブジェクトの識別子};

const 経路の区切り: &str = " / ";

/// @explain 参照の候補とは、参照の欄に結べるゲームオブジェクト1つの識別子と、選択欄に出す文字の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct 参照の候補 {
    先: ゲームオブジェクトの識別子,
    表示: String,
}

impl M不変Data for 参照の候補 {}
impl MValueObject for 参照の候補 {}

impl 参照の候補 {
    /// @explain @purpose 木のゲームオブジェクトから、経路を文字にした候補を作る。木に無いゲームオブジェクトなら無い。先から根へ親をたどって経路を求める(1つの候補だけが要るとき用であり、木の全部の候補は、`参照の候補Map` が走査の中で経路を積んで作る)。
    pub(in super::super) fn from木とゲームオブジェクト(木: &ゲームオブジェクトの木, 先: ゲームオブジェクトの識別子) -> Option<Self> {
        木.findゲームオブジェクト(先)?;
        let mut 根からの名前list: Vec<&str> = std::iter::successors(Some(先), |&現在| 木.find親(現在))
            .filter_map(|識別子| 木.findゲームオブジェクト(識別子))
            .map(|ゲームオブジェクト| ゲームオブジェクト.名前().文字列())
            .collect();
        根からの名前list.reverse();
        Some(Self::from先と名前の経路(先, &根からの名前list))
    }

    /// @explain 先と、根から先までの名前の列(根自身の名前が先頭)から作る。根の子から数えた経路で書き、根自身のときだけ根の名前を書く。
    pub(in super::super) fn from先と名前の経路(先: ゲームオブジェクトの識別子, 根からの名前list: &[&str]) -> Self {
        let 書く名前list = match 根からの名前list.split_first() {
            Some((_根の名前, 根の子から)) if 先 != ゲームオブジェクトの識別子::根 => 根の子から,
            _ => 根からの名前list,
        };
        Self {
            先, 表示: 書く名前list.join(経路の区切り)
        }
    }

    /// @explain @purpose 選択欄での順番を添えた候補。経路まで同じ候補を見分けるために使う。
    #[must_use]
    pub(in super::super) fn with順番を添えた値(&self, 順番: usize) -> Self {
        Self {
            表示: format!("{}（候補の{順番}番目）", self.表示),
            ..self.clone()
        }
    }

    pub(in super::super) fn 先(&self) -> ゲームオブジェクトの識別子 {
        self.先
    }

    pub(in super::super) fn 表示(&self) -> &str {
        &self.表示
    }
}
