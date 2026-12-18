//! @explain @contract @purpose 描く回数: 決まった回数を描く起動(画面の自動テストなど)が描く描画の数。最小の回数を下回らないことを、この型を生成する1か所で確認する。
//!
//! 複数の起動が別々に回数を持つと、片方だけが最小の回数を確認しない食い違いが起きる。そのため回数の正本をこの型に置き、計画の型はこの型を持つ。

use blitz_design::{MValueObject, M不変Data};
use thiserror::Error;

use crate::描画の数def::描画の数;
use crate::描画の番号def::描画の番号;
use crate::画面の自動テストdef::{シーンビュー4つの自動テストに要る描画の数, 通しの自動テストに要る描く回数の最小};

/// @explain @contract 描く回数の最小。画面の自動テストが、通しの自動テストの手順をすべてカメラを倒す描画より前に終え、その後にシーンビュー4つの自動テストの描画を足した回数であり、2つの自動テストの手順の表から導く。
const 描く回数の最小: u32 = 通しの自動テストに要る描く回数の最小 + シーンビュー4つの自動テストに要る描画の数;

/// @explain @contract 描く回数とは、決まった回数を描く起動が描く描画の数のことである。描く回数の最小以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 描く回数 {
    回数: 描画の数,
}

impl M不変Data for 描く回数 {}
impl MValueObject for 描く回数 {}

/// @explain 描く回数が少ないとは、描く回数として渡された数が描く回数の最小より少ないことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("描く回数{0}が最小の{描く回数の最小}より少ない")]
pub(crate) struct 描く回数の生成Error(u32);

impl M不変Data for 描く回数の生成Error {}
impl MValueObject for 描く回数の生成Error {}

impl 描く回数 {
    /// @explain @contract 回数が最小以上かを確認して描く回数を作る。最小より少なければエラーを返す。
    pub(crate) fn try_new(回数: u32) -> Result<Self, 描く回数の生成Error> {
        if 回数 < 描く回数の最小 {
            return Err(描く回数の生成Error(回数));
        }
        Ok(Self { 回数: 描画の数::from回数(回数) })
    }

    /// @explain @contract 定数の回数から作る。定数式の中で呼ぶと、最小より少ない回数はコンパイルエラーになる。
    pub(crate) const fn from定数(回数: u32) -> Self {
        assert!(回数 >= 描く回数の最小, "描く回数の定数が最小より少ない");
        Self { 回数: 描画の数::from回数(回数) }
    }

    /// @explain 終えた描画を含めて、予定された描く回数に達したか。
    pub(crate) fn すべて描き終えたか(self, 描画の番号: 描画の番号) -> bool {
        描画の番号.含めて数えた描画の数() >= self.回数
    }

    pub(crate) fn 最後の描画か(self, 描画の番号: 描画の番号) -> bool {
        描画の番号.含めて数えた描画の数() == self.回数
    }

    /// @explain @purpose @contract 回数から後ろの描画の数を除いた前の部分の、3分の1を描き終えた描画の番号。画面の自動テストがカメラを倒す描画であり、後ろの描画はシーンビュー4つの自動テストが使う。後ろの描画を足しても、カメラを倒す描画は動かない。
    pub(crate) fn 後ろの描画を除いた三分の一の描画の番号(self, 後ろの描画の数: u32) -> 描画の番号 {
        描画の番号::from番号(self.回数.回数().saturating_sub(後ろの描画の数) / 3)
    }
}
