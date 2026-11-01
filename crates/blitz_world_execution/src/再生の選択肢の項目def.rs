//! 項目の名前と説明と遊べる世界を所有し、ゲームのDLLの中の文字列を借りない。

use crate::再生の選択肢の名前def::再生の選択肢の名前;
use crate::遊べる世界kinddef::遊べる世界Kind;

/// 選択肢1つを表す、空でない名前と表示用の説明と、遊べる世界。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 再生の選択肢の項目 {
    名前: 再生の選択肢の名前,
    説明: String,
    遊べる世界: 遊べる世界Kind,
}

impl blitz_design::M不変Data for 再生の選択肢の項目 {}

impl 再生の選択肢の項目 {
    /// 名前と説明と遊べる世界の所有する値から項目を作る。
    pub fn from名前と説明と遊べる世界(名前: 再生の選択肢の名前, 説明: String, 遊べる世界: 遊べる世界Kind) -> Self {
        Self { 名前, 説明, 遊べる世界 }
    }

    /// エディターが選び、ゲームの入口へ返す名前を貸す。
    pub fn 名前(&self) -> &再生の選択肢の名前 {
        &self.名前
    }

    /// 項目の表示に使う説明を貸す。
    pub fn 説明(&self) -> &str {
        &self.説明
    }

    /// ゲームが宣言した、この選択肢が遊べる世界を返す。
    pub fn 遊べる世界(&self) -> 遊べる世界Kind {
        self.遊べる世界
    }
}
