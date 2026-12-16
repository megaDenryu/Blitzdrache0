//! 移動キー: 押しているあいだ視点を動かす W・A・S・D・Q・E と4つの矢印キーと、押しているキーの組から決める移動の向き。
//! W・A・S・D・Q・E の割り当ては Unity と同じである。W で前、S で後ろ、D で右、A で左、E で上、Q で下へ動かし、対になるキーを同時に押すと打ち消し合う。Unity と同じく、W・A・S・D・Q・E は右ボタンで見回しているあいだだけ効く(説明書「3.2 キーで動かす」)。W・E は、見回していないあいだはギズモの操作の種類を選ぶショートカット(W で動かす・E で回す。R で大きさを変える)であり、見回しているあいだだけ視点を動かす移動キーになる(説明書「2.5 キーが効くとき」)。
//! 矢印キーは Unity と同じく W・A・S・D と同じ向きへ動かし(上で前、下で後ろ、右で右、左で左)、右ボタンを押さなくても効く。W と上の矢印キーを両方押して片方を放しても動き続けるよう、押し下げは場所ごとに書き留める。

use blitz_chunk_editing_view::シフトキーの状態;
use blitz_design::{MValueObject, M不変Data};

/// 移動キーとは、押しているあいだ視点を前・後ろ・右・左・上・下のどれへ動かすかを決める6つのキーのどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 移動キー {
    前へ,
    後ろへ,
    右へ,
    左へ,
    上へ,
    下へ,
}

impl M不変Data for 移動キー {}
impl MValueObject for 移動キー {}

/// 移動キーの場所とは、移動キーが W・A・S・D・Q・E の文字キーか、矢印キーかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 移動キーの場所 {
    文字キー,
    矢印キー,
}

impl M不変Data for 移動キーの場所 {}
impl MValueObject for 移動キーの場所 {}

/// 移動キーの出来事とは、移動キーを押したか、放したか、シフトキーの状態が変わったか、ウインドウがキーボードのフォーカスを失って全部のキーを放したとみなすかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 移動キーの出来事 {
    押した(移動キー, 移動キーの場所),
    放した(移動キー, 移動キーの場所),
    シフトキーの変化(シフトキーの状態),
    すべて放した,
}

impl M不変Data for 移動キーの出来事 {}
impl MValueObject for 移動キーの出来事 {}

/// 軸の向きとは、1つの軸に沿って負の向きへ動くか、動かないか、正の向きへ動くかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 軸の向き {
    負,
    零,
    正,
}

impl M不変Data for 軸の向き {}
impl MValueObject for 軸の向き {}

impl 軸の向き {
    /// 正の向きのキーと負の向きのキーを押しているかから決める。両方を押していれば打ち消し合って動かない。
    pub(crate) fn from対のキー(正の向きを押しているか: bool, 負の向きを押しているか: bool) -> Self {
        match (正の向きを押しているか, 負の向きを押しているか) {
            (true, false) => Self::正,
            (false, true) => Self::負,
            (true, true) | (false, false) => Self::零,
        }
    }

    /// 移動の量へ掛ける符号。負は-1、零は0、正は1である。
    pub(crate) fn 符号(self) -> f32 {
        match self {
            Self::負 => -1.0,
            Self::零 => 0.0,
            Self::正 => 1.0,
        }
    }
}

/// キーで求めた移動の向きとは、押している移動キーの組が求める、前後・左右・上下の3つの軸の向きの組のことである。前・右・上が正の向きである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct キーで求めた移動の向き {
    前後: 軸の向き,
    左右: 軸の向き,
    上下: 軸の向き,
}

impl M不変Data for キーで求めた移動の向き {}
impl MValueObject for キーで求めた移動の向き {}

impl キーで求めた移動の向き {
    /// 前後・左右・上下の軸の向きから作る。
    pub(crate) fn from軸の向き(前後: 軸の向き, 左右: 軸の向き, 上下: 軸の向き) -> Self {
        Self { 前後, 左右, 上下 }
    }

    /// 前へ動くなら正、後ろへ動くなら負。
    pub(crate) fn 前後(&self) -> 軸の向き {
        self.前後
    }

    /// 右へ動くなら正、左へ動くなら負。
    pub(crate) fn 左右(&self) -> 軸の向き {
        self.左右
    }

    /// どの軸にも動かないか。対になるキーを両方押しているときも動かない。
    pub(crate) fn 動かないか(&self) -> bool {
        [self.前後, self.左右, self.上下].iter().all(|軸| *軸 == 軸の向き::零)
    }

    /// 上へ動くなら正、下へ動くなら負。
    pub(crate) fn 上下(&self) -> 軸の向き {
        self.上下
    }
}
