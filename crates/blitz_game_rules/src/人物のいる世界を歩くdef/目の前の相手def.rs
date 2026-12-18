//! @explain @purpose @see 目の前の相手: 話しかけの届く範囲にいる、話しかけられる、いちばん近い1人の識別子と名前。
//! 話しかけの案内の板が名前を出し、決定を押した刻みの決定Commandが識別子を町の会話へ渡す。同じ値を読むので、案内に出た人と決定で話しかける人は食い違わない。
//! 参照: `_doc/設計/会話の画面と再生中の会話の反映の実装の設計.md`「判断5」

use blitz_design::M不変Data;
use blitz_person::{人物の名前, 人物の識別子};

use super::ゲームの中の人物def::ゲームの中の人物;

/// @explain 目の前の相手とは、プレイヤーの話しかけの届く範囲にいる、話しかけられる、いちばん近い1人の識別子と名前の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 目の前の相手 {
    識別子: 人物の識別子,
    名前: 人物の名前,
}

impl M不変Data for 目の前の相手 {}

impl 目の前の相手 {
    pub(super) fn from人物(人物: &ゲームの中の人物) -> Self {
        Self {
            識別子: 人物.識別子().clone(),
            名前: 人物.名前().clone(),
        }
    }

    /// @explain 決定Command で町の会話へ渡す、相手の識別子。
    pub(super) fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    /// @explain 話しかけの案内の板に出す、相手の名前の文字列。
    pub(super) fn 名前の文字列(&self) -> &str {
        self.名前.文字列()
    }
}
