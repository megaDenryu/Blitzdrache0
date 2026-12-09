//! 進行に照らした場面: 名前で書いた会話の場面と、それを進行の定義の番号へ解いた条件の組。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::解いた進行の条件;
use blitz_rpg_conversation::会話で選ぶ場面;

use crate::会話の場面;

/// 進行に照らした場面とは、人物定義の会話の場面1つと、その場面の条件を進行の定義の番号へ解いた条件と、場面の番号(1から数える)の組のことである。読んだ人物のフォルダーが持つ値を借りて見せるだけで、所有しない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 進行に照らした場面<'人物> {
    場面番号: usize,
    場面: &'人物 会話の場面,
    条件: &'人物 解いた進行の条件,
}

impl M不変Data for 進行に照らした場面<'_> {}
impl MValueObject for 進行に照らした場面<'_> {}

impl<'人物> 進行に照らした場面<'人物> {
    // 条件が場面の条件を解いたものであることは、読んだ人物のフォルダーを作る側が確認済みである。
    pub(crate) fn new(場面番号: usize, 場面: &'人物 会話の場面, 条件: &'人物 解いた進行の条件) -> Self {
        Self { 場面番号, 場面, 条件 }
    }

    /// 人物の会話の場面の並びでの番号。1から数える。
    pub fn 場面番号(&self) -> usize {
        self.場面番号
    }

    /// 名前で書いた元の会話の場面。
    pub fn 場面(&self) -> &'人物 会話の場面 {
        self.場面
    }

    /// 場面の条件を進行の定義の番号へ解いた条件。
    pub fn 条件(&self) -> &'人物 解いた進行の条件 {
        self.条件
    }
}

impl 会話で選ぶ場面 for 進行に照らした場面<'_> {
    fn 進行の条件(&self) -> &解いた進行の条件 {
        self.条件
    }

    fn 会話が空か(&self) -> bool {
        self.場面.会話().行list().is_empty()
    }
}
