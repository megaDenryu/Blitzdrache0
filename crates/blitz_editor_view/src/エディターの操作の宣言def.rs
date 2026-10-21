//! エディターの操作の宣言: メニュー・ボタンの説明・近道・ヘルプが共通で読む1行。
use crate::{メニューの見出し, 押せる条件, 操作の表示の文言, 画面から求めた操作, 近道の組, 道具のパネル};
use blitz_design::{MValueObject, M不変Data};
use std::borrow::Cow;
#[path = "エディターの操作の宣言def/ヘルプとメニューの条件.rs"]
mod ヘルプとメニューの条件;
#[path = "エディターの操作の宣言def/操作の固定の表記def.rs"]
mod 操作の固定の表記def;
use 操作の固定の表記def::操作の固定の表記;

/// エディターの操作の宣言とは、操作の識別子・メニューの見出し・表示の文言・近道・押せる条件の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct エディターの操作の宣言 {
    操作: 画面から求めた操作,
    見出し: メニューの見出し,
    文言: 操作の表示の文言,
    近道: 近道の組,
    押せる条件: 押せる条件,
}
impl M不変Data for エディターの操作の宣言 {}
impl MValueObject for エディターの操作の宣言 {}

impl エディターの操作の宣言 {
    /// 識別子・見出し・文言・近道・押せる条件から作る。
    pub const fn new(操作: 画面から求めた操作, 見出し: メニューの見出し, 文言: 操作の表示の文言, 近道: 近道の組, 押せる条件: 押せる条件) -> Self {
        Self {
            操作, 見出し, 文言, 近道, 押せる条件
        }
    }
    /// 操作の識別子を返す。
    pub fn 操作(&self) -> 画面から求めた操作 {
        self.操作
    }
    /// 操作を出すメニューの見出しを返す。
    pub fn 見出し(&self) -> メニューの見出し {
        self.見出し
    }
    /// 操作の名前を決める文言を返す。
    pub fn 文言(&self) -> 操作の表示の文言 {
        self.文言
    }
    /// 近道のキーの組を返す。
    pub fn 近道(&self) -> 近道の組 {
        self.近道
    }
    /// 押せるかを決める材料を返す。
    pub fn 押せる条件(&self) -> 押せる条件 {
        self.押せる条件
    }
    /// 全部の近道を表記し、複数ならスラッシュで区切る。
    pub fn 近道の表記(&self) -> Cow<'static, str> {
        match 操作の固定の表記::宣言から読む(self) {
            Some(表記) => Cow::Borrowed(表記.近道の表記()),
            None => Cow::Owned(self.近道.並べる().map(|キー| キー.表記()).collect::<Vec<_>>().join(" / ")),
        }
    }
    /// 操作の説明に近道を添える。近道が無ければ説明だけを返す。
    pub fn ボタンの説明(&self, 道具: &impl 道具のパネル) -> Cow<'static, str> {
        if let Some(説明) = 操作の固定の表記::宣言から読む(self).and_then(操作の固定の表記::ボタンの説明) {
            return Cow::Borrowed(説明);
        }
        let 説明 = self.文言.説明(道具);
        let 近道 = self.近道の表記();
        if 近道.is_empty() { 説明 } else { Cow::Owned(format!("{説明} ({近道})")) }
    }
}
