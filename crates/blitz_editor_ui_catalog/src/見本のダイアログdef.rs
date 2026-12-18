//! @explain 見本のダイアログ: モーダルとウインドウの区別。
//! マスに置くと、モーダルは後ろの操作を止めてカタログ全体を触れなくし、ウインドウは表の上に浮いて見本を覆う。そのため、マスにはボタンだけを置き、ダイアログは画面の根へ1つずつ開く。

use blitz_design::{MValueObject, M不変Data};

use crate::見本の行::{並べる行, 容器の行};

/// @explain 見本のダイアログとは、カタログがマスのボタンで1つずつ開く、モーダルとウインドウの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 見本のダイアログ {
    /// @explain 画面を覆って、後ろの操作を止める区画。
    モーダル,
    /// @explain 浮いてドラッグできるウインドウ。
    ウインドウ,
}
impl M不変Data for 見本のダイアログ {}
impl MValueObject for 見本のダイアログ {}

impl 見本のダイアログ {
    /// @explain このダイアログに対応する、表の行。ダイアログを開くボタンを置くマスと、開いたダイアログが描き手を呼んだ記録を書くマスの行である。
    pub(crate) const fn 行(self) -> 並べる行 {
        match self {
            Self::モーダル => 並べる行::容器(容器の行::モーダル),
            Self::ウインドウ => 並べる行::容器(容器の行::ウインドウ),
        }
    }

    /// @explain ダイアログの名前。マスのボタンの文字に使う。
    pub(crate) const fn 名前(self) -> &'static str {
        match self {
            Self::モーダル => "モーダル",
            Self::ウインドウ => "ウインドウ",
        }
    }
}
