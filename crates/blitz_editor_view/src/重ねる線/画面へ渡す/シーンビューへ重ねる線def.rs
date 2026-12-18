//! @explain @purpose @see シーンビューへ重ねる線: 層6が描画ごとに求め、シーンビューの欄の矩形の上へ egui で重ねて描く折れ線の並び。ギズモの線と、層6が足す、そのほかの線(骨の線など)がこの型で届く。同じ描画のうちは、足した順に積み重なり、後に足した線が上に描かれる。
//! 工程: 画面へ渡す。層6が求めた折れ線を、シーンビューの矩形へ渡す一覧である。
//! 点は、シーンを描く物理画素の矩形の左上を原点に、右と下へ測った物理画素の数で持つ。層4は、論理画素あたりの物理画素数で論理の点へ直して描く。
//! 色は見た目の名前(軸の色・強調の色・白・橙)だけを受け取り、線が何を表すか(骨など)を知らない。軸の色は座標軸で名指し、値は `軸の色` の1か所から読む。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の8。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::物理画素の実数;
use blitz_editor_core::座標軸;

/// @explain 重ねる点とは、シーンを描く矩形の左上から右へ測った物理画素の実数と、下へ測った物理画素の実数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 重ねる点 {
    右へ: 物理画素の実数,
    下へ: 物理画素の実数,
}

impl M不変Data for 重ねる点 {}
impl MValueObject for 重ねる点 {}

impl 重ねる点 {
    pub fn new(右へ: 物理画素の実数, 下へ: 物理画素の実数) -> Self {
        Self { 右へ, 下へ }
    }

    pub fn 右へ(&self) -> 物理画素の実数 {
        self.右へ
    }

    pub fn 下へ(&self) -> 物理画素の実数 {
        self.下へ
    }
}

/// @explain 重ねる色とは、重ねる線の色の見た目の名前のことであり、軸の色と、つかんでいる線の強調の黄と、白と、橙である。軸の色の値は `軸の色` が持つ。線が何を表すかは、色を選ぶ層6と層5と層4の形の工程が決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 重ねる色 {
    /// @explain その座標軸の色(`軸の色`)。
    軸(座標軸),
    /// @explain つかんでいる取っ手を強調する色。
    黄,
    /// @explain 白(`#ffffff`)。
    白,
    /// @explain 橙(`#f97316`)。
    橙,
}

impl M不変Data for 重ねる色 {}
impl MValueObject for 重ねる色 {}

#[derive(Debug, Clone, PartialEq)]
pub struct 重ねる折れ線 {
    色: 重ねる色,
    点の並び: Vec<重ねる点>,
}

impl M不変Data for 重ねる折れ線 {}
impl MValueObject for 重ねる折れ線 {}

impl 重ねる折れ線 {
    pub fn new(色: 重ねる色, 点の並び: Vec<重ねる点>) -> Self {
        Self { 色, 点の並び }
    }

    pub fn 色(&self) -> 重ねる色 {
        self.色
    }

    pub fn 点の並び(&self) -> &[重ねる点] {
        &self.点の並び
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct シーンビューへ重ねる線 {
    折れ線の並び: Vec<重ねる折れ線>,
}

impl M不変Data for シーンビューへ重ねる線 {}
impl MValueObject for シーンビューへ重ねる線 {}

impl シーンビューへ重ねる線 {
    pub fn new(折れ線の並び: Vec<重ねる折れ線>) -> Self {
        Self { 折れ線の並び }
    }

    pub fn 折れ線の並び(&self) -> &[重ねる折れ線] {
        &self.折れ線の並び
    }

    /// @explain 足す線の折れ線を、この線の折れ線の後ろへ足した線。後に足した折れ線が上に描かれる。
    #[must_use]
    pub fn with線を足した(self, 足す線: シーンビューへ重ねる線) -> Self {
        Self {
            折れ線の並び: self.折れ線の並び.into_iter().chain(足す線.折れ線の並び).collect(),
        }
    }
}
