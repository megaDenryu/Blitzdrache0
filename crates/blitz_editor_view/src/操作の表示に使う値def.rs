//! 操作の表示に使う値: 層6が道具と履歴から求め、メニューの可否・印・履歴の名前へ渡す描画前の値。

use crate::{履歴の操作, 次の履歴の項目};
use blitz_design::{MValueObject, M不変Data};

/// 操作の表示に使う値とは、選択の有無・建物の選択の有無・地面に沿わせる働きの入り切り・操作中のパネルがシーンビューかと、履歴の操作の名前の組のことである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 操作の表示に使う値 {
    選んでいるものがあるか: bool,
    建物を選んでいるか: bool,
    地面に沿わせているか: bool,
    操作中のパネルがシーンビューか: bool,
    次の履歴の項目: Option<次の履歴の項目>,
}

impl M不変Data for 操作の表示に使う値 {}
impl MValueObject for 操作の表示に使う値 {}

impl 操作の表示に使う値 {
    /// 選択が無く、地面に沿わせず、履歴の名前を出さない値を作る。
    pub fn 何も選んでいない値() -> Self {
        Self::default()
    }

    /// 選んでいるものの有無を替えた値を返す。
    #[must_use]
    pub fn with選んでいるものの有無(self, 選んでいるものがあるか: bool) -> Self {
        Self { 選んでいるものがあるか, ..self }
    }

    /// 建物の選択の有無を替えた値を返す。
    #[must_use]
    pub fn with建物の選択の有無(self, 建物を選んでいるか: bool) -> Self {
        Self { 建物を選んでいるか, ..self }
    }

    /// 地面に沿わせる働きの入り切りを替えた値を返す。
    #[must_use]
    pub fn with地面に沿わせるか(self, 地面に沿わせているか: bool) -> Self {
        Self { 地面に沿わせているか, ..self }
    }

    /// 操作中のパネルがシーンビューかを替えた値を返す。視点の向きの行とボタンを押せるかに使う。
    #[must_use]
    pub fn with操作中のパネルがシーンビューか(self, 操作中のパネルがシーンビューか: bool) -> Self {
        Self {
            操作中のパネルがシーンビューか, ..self
        }
    }

    /// 表示の値は次の履歴の項目を替えた値を返す。ファイルを開いていなければ項目の組が無い。
    #[must_use]
    pub fn with次の履歴の項目(self, 次の履歴の項目: Option<次の履歴の項目>) -> Self {
        Self { 次の履歴の項目, ..self }
    }
    /// 表示の値は開いているファイルの次の履歴の項目を貸す。
    pub fn 次の履歴の項目(&self) -> Option<&次の履歴の項目> {
        self.次の履歴の項目.as_ref()
    }

    /// 選んでいるものがあるか。
    pub fn 選んでいるものがあるか(&self) -> bool {
        self.選んでいるものがあるか
    }
    /// 建物を選んでいるか。
    pub fn 建物を選んでいるか(&self) -> bool {
        self.建物を選んでいるか
    }
    /// 地面に沿わせているか。
    pub fn 地面に沿わせているか(&self) -> bool {
        self.地面に沿わせているか
    }
    /// 操作中のパネルがシーンビューか。
    pub fn 操作中のパネルがシーンビューか(&self) -> bool {
        self.操作中のパネルがシーンビューか
    }
    /// 履歴の操作に添える名前を返す。
    pub fn 履歴の操作の名前(&self, 操作: 履歴の操作) -> Option<&str> {
        self.次の履歴の項目()?.操作の名前(操作).map(crate::履歴の操作の名前::表記)
    }
}
