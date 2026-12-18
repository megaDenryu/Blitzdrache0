//! @explain @coupled エディターの操作の宣言: 操作登録表の1行。メニュー・ボタンの説明・ショートカット・ヘルプ・ツールバーの構成の保存が共通で読む。
use crate::{ショートカットの組, 保存キー, 押せる条件, 操作の区分, 操作の表示の文言, 画面から求めた操作, 記号, 道具のパネル};
use blitz_design::{MValueObject, M不変Data};
use std::borrow::Cow;
#[path = "エディターの操作の宣言def/すべての機能とツールバーの条件.rs"]
mod すべての機能とツールバーの条件;
#[path = "エディターの操作の宣言def/操作の固定の表記def.rs"]
mod 操作の固定の表記def;
use 操作の固定の表記def::操作の固定の表記;

/// @proof エディターの操作の宣言とは、操作の識別子・区分・表示の文言・ショートカット・押せる条件・保存キーと、ツールバーのボタンに出す記号(無いこともある)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct エディターの操作の宣言 {
    操作: 画面から求めた操作,
    区分: 操作の区分,
    文言: 操作の表示の文言,
    ショートカット: ショートカットの組,
    押せる条件: 押せる条件,
    保存キー: 保存キー,
    記号: Option<記号>,
}
impl M不変Data for エディターの操作の宣言 {}
impl MValueObject for エディターの操作の宣言 {}

impl エディターの操作の宣言 {
    pub const fn new(操作: 画面から求めた操作, 区分: 操作の区分, 文言: 操作の表示の文言, ショートカット: ショートカットの組, 押せる条件: 押せる条件, 保存キー: 保存キー) -> Self {
        Self {
            操作,
            区分,
            文言,
            ショートカット,
            押せる条件,
            保存キー,
            記号: None,
        }
    }
    /// @explain ツールバーのボタンに出す記号を付けた値。記号を持たない行は、ツールバーで字のボタンになる。
    #[must_use]
    pub const fn with記号(self, 記号: 記号) -> Self {
        Self { 記号: Some(記号), ..self }
    }
    /// @explain @contract 表示の文言を置き換えた値。そのほかの項目(操作・区分・ショートカット・押せる条件・保存キー・記号)は元のままである。
    #[must_use]
    pub const fn with文言(self, 文言: 操作の表示の文言) -> Self {
        Self { 文言, ..self }
    }
    /// @explain @coupled ツールバーのボタンに出す記号。編集モードの行は記号を持たず、ツールバーは番号の道具の名乗りから記号を取る。
    pub fn 記号(&self) -> Option<記号> {
        self.記号
    }
    pub fn 操作(&self) -> 画面から求めた操作 {
        self.操作
    }
    pub fn 区分(&self) -> 操作の区分 {
        self.区分
    }
    pub fn 文言(&self) -> 操作の表示の文言 {
        self.文言
    }
    pub fn ショートカット(&self) -> ショートカットの組 {
        self.ショートカット
    }
    pub fn 押せる条件(&self) -> 押せる条件 {
        self.押せる条件
    }
    /// @explain ツールバーの構成を保存するときに、この行を指す文字列を返す。
    pub fn 保存キー(&self) -> 保存キー {
        self.保存キー
    }
    /// @explain 全部のショートカットを表記し、複数ならスラッシュで区切る。
    pub fn ショートカットの表記(&self) -> Cow<'static, str> {
        match 操作の固定の表記::find宣言の表記(self) {
            Some(表記) => Cow::Borrowed(表記.ショートカットの表記()),
            None => Cow::Owned(self.ショートカット.iterショートカットキー().map(|キー| キー.表記()).collect::<Vec<_>>().join(" / ")),
        }
    }
    /// @explain 操作の説明にショートカットを添える。ショートカットが無ければ説明だけを返す。
    pub fn ボタンの説明(&self, 道具: &impl 道具のパネル) -> Cow<'static, str> {
        if let Some(説明) = 操作の固定の表記::find宣言の表記(self).and_then(操作の固定の表記::ボタンの説明) {
            return Cow::Borrowed(説明);
        }
        let 説明 = self.文言.説明(道具);
        let ショートカット = self.ショートカットの表記();
        if ショートカット.is_empty() { 説明 } else { Cow::Owned(format!("{説明} ({ショートカット})")) }
    }
}
