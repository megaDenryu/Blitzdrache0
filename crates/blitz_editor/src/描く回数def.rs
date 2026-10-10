//! 描く回数: 決まった回数を描く起動(画面の確かめと地形の焼き直しの計測)が描く描画の数。最小の回数を下回らないことをこの型の生成が1か所で確かめる。
//!
//! 2つの起動が別々に回数を持つと、片方だけが最小を確かめない食い違いが起きる。そのため回数の正本をこの型に置き、計画の型はこの型を持つ。

use blitz_design::{MValueObject, M不変Data};
use thiserror::Error;

use crate::画面の確かめdef::通しの確かめに要る描く回数の最小;

/// 描く回数の最小。画面の確かめが、通しの確かめの手順をすべて、カメラを倒す描画(回数の3分の1)より前に終えるための回数であり、通しの確かめの手順の表から導く。
const 描く回数の最小: u32 = 通しの確かめに要る描く回数の最小;

/// 描く回数とは、決まった回数を描く起動が描く描画の数のことである。描く回数の最小以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 描く回数 {
    回数: u32,
}

impl M不変Data for 描く回数 {}
impl MValueObject for 描く回数 {}

/// 描く回数が少ないとは、描く回数として渡された数が描く回数の最小より少ないことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("描く回数{0}が最小の{描く回数の最小}より少ない")]
pub(crate) struct 描く回数の生成Error(u32);

impl M不変Data for 描く回数の生成Error {}
impl MValueObject for 描く回数の生成Error {}

impl 描く回数 {
    /// 数を確かめて描く回数にする。最小より少なければ拒む。
    pub(crate) fn try_new(回数: u32) -> Result<Self, 描く回数の生成Error> {
        if 回数 < 描く回数の最小 {
            return Err(描く回数の生成Error(回数));
        }
        Ok(Self { 回数 })
    }

    /// 定数の回数から作る。定数の文脈で呼ぶと、最小より少ない回数はコンパイルの時に止まる。
    pub(crate) const fn from定数(回数: u32) -> Self {
        assert!(回数 >= 描く回数の最小, "描く回数の定数が最小より少ない");
        Self { 回数 }
    }

    /// 済んだ描画の数が、この回数に届いたか。
    pub(crate) fn 描き終えたか(self, 済んだ描画の数: u32) -> bool {
        済んだ描画の数 >= self.回数
    }

    /// 番号(0から数える)の描画が最後の描画か。
    pub(crate) fn 最後の描画か(self, 描画の番号: u32) -> bool {
        描画の番号.checked_add(1) == Some(self.回数)
    }

    /// 回数の3分の1を描き終えた描画の番号(0から数える)。画面の確かめがカメラを倒す描画である。
    pub(crate) fn 三分の一の描画の番号(self) -> u32 {
        self.回数 / 3
    }

    /// 回数の数。報告の行と、焼き直した回数との突き合わせだけが読む。
    pub(crate) fn 数(self) -> u32 {
        self.回数
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{描く回数, 描く回数の最小, 描く回数の生成Error};

    #[test]
    fn 最小より少ない回数を拒み最小以上を受ける() {
        assert_eq!(描く回数::try_new(描く回数の最小 - 1), Err(描く回数の生成Error(描く回数の最小 - 1)));
        assert_eq!(描く回数::try_new(描く回数の最小).unwrap().数(), 描く回数の最小);
    }

    #[test]
    fn 描き終えたかと最後の描画かは回数の境で切り替わる() {
        let 回数 = 描く回数::try_new(120).unwrap();
        assert!(!回数.描き終えたか(119));
        assert!(回数.描き終えたか(120));
        assert!(回数.最後の描画か(119));
        assert!(!回数.最後の描画か(118));
        assert!(!回数.最後の描画か(120));
        assert_eq!(回数.三分の一の描画の番号(), 40);
    }
}
