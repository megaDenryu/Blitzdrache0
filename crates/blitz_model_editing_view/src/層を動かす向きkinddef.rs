//! 層を動かす向きKind: 選んだ層の欄の4つのボタン(一番上へ・上へ・下へ・一番下へ)が表す、層を動かす向きの区別と、向きから動かした後の添字を求める計算。
//! 動かした後の添字は、コアの層を動かすコマンドが取る添字(動かした後の操作の層の列での添字)である。動けない向き(一番上の層を上へ動かすなど)は添字を持たず、ボタンを押せなくする。
//! 参照: `_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務B1の設計.md` の判断B1-2。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::操作の層の添字;

/// 層を動かす向きKindとは、選んだ層を、操作の層の列の一番上へ・1つ上へ・1つ下へ・一番下へ動かす、のどれかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 層を動かす向きKind {
    /// 一番上の位置へ動かす。
    一番上へ,
    /// 1つ上の位置へ動かす。
    上へ,
    /// 1つ下の位置へ動かす。
    下へ,
    /// 元の形の層のすぐ上の位置(操作の層の列の先頭)へ動かす。
    一番下へ,
}

impl M不変Data for 層を動かす向きKind {}
impl MValueObject for 層を動かす向きKind {}

impl 層を動かす向きKind {
    /// 4つの向き。選んだ層の欄のボタンを、この順に並べる。
    pub(crate) const 全部: [Self; 4] = [Self::一番上へ, Self::上へ, Self::下へ, Self::一番下へ];

    /// ボタンに出す名前。
    pub(crate) fn 名前(self) -> &'static str {
        match self {
            Self::一番上へ => "一番上へ",
            Self::上へ => "上へ",
            Self::下へ => "下へ",
            Self::一番下へ => "一番下へ",
        }
    }

    /// 今の添字の層をこの向きへ動かした後の、操作の層の列での添字。動かしても位置が変わらない(動けない)向きなら None を返す。
    pub(crate) fn 動かした後の添字(self, 元の添字: 操作の層の添字, 操作の層の数: usize) -> Option<操作の層の添字> {
        let 元 = 元の添字.添字();
        let 一番上 = 操作の層の数.checked_sub(1)?;
        let 先 = match self {
            Self::一番上へ => 一番上,
            Self::上へ => 元.checked_add(1)?,
            Self::下へ => 元.checked_sub(1)?,
            Self::一番下へ => 0,
        };
        (先 <= 一番上 && 先 != 元).then_some(操作の層の添字::from添字(先))
    }
}
