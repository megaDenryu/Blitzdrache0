//! @explain 場面の条件: 会話の場面が合う進行(章と時間帯)の指定。

#[path = "場面の条件def/進行の条件へ変換する工程.rs"]
mod 進行の条件へ変換する工程;

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::時間帯の名前;

use crate::章の範囲;

/// @proof @contract 場面の条件とは、会話の場面を有効にする章の範囲と時間帯の List を持つ値のことである。指定を省いた項目は、どの章・どの時間帯でも条件を満たすものとして扱う。名前を進行の定義の番号へ変換する処理は人物のフォルダーを読むときに行い、この値は名前で書いた条件のデータだけを持つ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 場面の条件 {
    章: 章の範囲,
    時間帯list: Vec<時間帯の名前>,
}

impl M不変Data for 場面の条件 {}
impl MValueObject for 場面の条件 {}

impl 場面の条件 {
    #[must_use]
    pub fn with章(self, 章: 章の範囲) -> Self {
        Self { 章, ..self }
    }

    /// @contract 時間帯の List を置き換えた場面の条件。空の List は、どの時間帯でも条件を満たすことを表す。
    #[must_use]
    pub fn with時間帯list(self, 時間帯list: Vec<時間帯の名前>) -> Self {
        Self { 時間帯list, ..self }
    }

    pub fn 章(&self) -> &章の範囲 {
        &self.章
    }

    /// @contract 時間帯の List。空ならどの時間帯でも条件を満たす。
    pub fn 時間帯list(&self) -> &[時間帯の名前] {
        &self.時間帯list
    }
}
