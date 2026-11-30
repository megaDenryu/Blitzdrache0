//! 操作のボタンの表示: ツールバーと視点の向きの、操作のボタン1個の木を組むために要る名前・選び方・押せるか・説明の組。
//! 値は、操作の入口が操作の宣言と道具と描画ごとの値から作る。UI のカタログは、見本の値を作って同じ木の組み立てへ渡す。

use blitz_design::{MValueObject, M不変Data};

use crate::{操作のボタンの選び方, 画面から求めた操作};

/// 操作のボタンの表示とは、ツールバーと視点の向きの操作のボタン1個が、押すと求める操作・ボタンに書く名前・選び方・押せるか・カーソルを乗せたときに出す説明の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 操作のボタンの表示 {
    操作: 画面から求めた操作,
    名前: String,
    選び方: 操作のボタンの選び方,
    押せるか: bool,
    説明: String,
}

impl M不変Data for 操作のボタンの表示 {}
impl MValueObject for 操作のボタンの表示 {}

impl 操作のボタンの表示 {
    /// 押すと求める操作とボタンに書く名前から、押すだけで押せて、説明が名前と同じボタンの表示を作る。
    pub fn from操作と名前(操作: 画面から求めた操作, 名前: impl Into<String>) -> Self {
        let 名前 = 名前.into();
        Self {
            操作,
            説明: 名前.clone(),
            名前,
            選び方: 操作のボタンの選び方::押すだけ,
            押せるか: true,
        }
    }

    /// 選び方を置き換えた値。
    #[must_use]
    pub fn with選び方(&self, 選び方: 操作のボタンの選び方) -> Self {
        Self { 選び方, ..self.clone() }
    }

    /// 押せるかを置き換えた値。
    #[must_use]
    pub fn with押せるか(&self, 押せるか: bool) -> Self {
        Self { 押せるか, ..self.clone() }
    }

    /// カーソルを乗せたときに出す説明を置き換えた値。
    #[must_use]
    pub fn with説明(&self, 説明: impl Into<String>) -> Self {
        Self {
            説明: 説明.into(),
            ..self.clone()
        }
    }

    /// 押すと求める操作。ボタンの右クリックのメニューが指す操作でもある。
    pub(crate) fn 操作(&self) -> 画面から求めた操作 {
        self.操作
    }

    /// ボタンに書く名前。
    pub(crate) fn 名前(&self) -> &str {
        &self.名前
    }

    /// 選び方。
    pub(crate) fn 選び方(&self) -> 操作のボタンの選び方 {
        self.選び方
    }

    /// 押せるか。
    pub(crate) fn 押せるか(&self) -> bool {
        self.押せるか
    }

    /// カーソルを乗せたときに出す説明。
    pub(crate) fn 説明(&self) -> &str {
        &self.説明
    }
}
