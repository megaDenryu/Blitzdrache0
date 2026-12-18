//! @explain 番号付きの台本の場面: 台本の場面への参照と、人物の場面のListでの番号の組。

use blitz_progress::進行の条件;
use blitz_rpg_conversation::会話の場面の判定対象;

use crate::台本の場面;

/// @explain @coupled @contract 番号付きの台本の場面とは、台本の場面への参照と、人物の場面のListでの番号(1から数える)の組のことである。人物定義の核の `進行に照らした場面` の場面番号と同じ数え方であり、`judge-scenes` の `場面番号` と同じ値になる。
/// 台本が持つ場面を借りて見せるだけで、所有しない。参照を持つため `M不変Data` を名乗らない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 番号付きの台本の場面<'台本> {
    場面番号: usize,
    場面: &'台本 台本の場面,
}

impl<'台本> 番号付きの台本の場面<'台本> {
    // @contract 番号が人物の場面のListでの位置に1を足した値であることを、呼ぶ側(台本)が保証する。
    pub(crate) fn from場面番号と場面(場面番号: usize, 場面: &'台本 台本の場面) -> Self {
        Self { 場面番号, 場面 }
    }

    /// @explain 人物の場面のListでの番号。1から数える。
    pub fn 場面番号(&self) -> usize {
        self.場面番号
    }

    pub fn 場面(&self) -> &'台本 台本の場面 {
        self.場面
    }
}

impl 会話の場面の判定対象 for 番号付きの台本の場面<'_> {
    fn 進行の条件(&self) -> &進行の条件 {
        self.場面.進行の条件()
    }

    fn 会話が空か(&self) -> bool {
        self.場面.会話が空か()
    }
}
