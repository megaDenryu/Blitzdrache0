//! @explain 色の成分Kind: 色の欄の赤・緑・青のどれか。色の欄の3つの数の欄が、どの成分を動かすかと、数の欄の前に添える文字と、読み上げの名前の後半を、成分ごとに答える。

use blitz_editor_core::{欄の色, 欄の色の成分};

// @explain 色の成分Kindとは、色の欄の赤・緑・青のどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 色の成分Kind {
    赤,
    緑,
    青,
}

impl 色の成分Kind {
    // @explain 色の欄に並べる順の全部。
    pub(super) const 全部: [Self; 3] = [Self::赤, Self::緑, Self::青];

    // @explain 成分の名前。数の欄の前に添える文字と、読み上げの名前の後半に使う。
    pub(super) fn 名前(self) -> &'static str {
        match self {
            Self::赤 => "赤",
            Self::緑 => "緑",
            Self::青 => "青",
        }
    }

    // @explain 色のこの成分。
    pub(super) fn 成分(self, 色: 欄の色) -> 欄の色の成分 {
        match self {
            Self::赤 => 色.赤(),
            Self::緑 => 色.緑(),
            Self::青 => 色.青(),
        }
    }

    // @explain @contract この成分だけを、数の欄が通知した倍精度の値から作った成分へ置き換えた色。打った値とドラッグした値は整数へ丸め、範囲の外は端へ寄せる。
    pub(super) fn 成分を置き換えた色(self, 色: 欄の色, 数の欄の値: f64) -> 欄の色 {
        let 成分 = 欄の色の成分::from数の欄の値(数の欄の値);
        match self {
            Self::赤 => 色.with赤(成分),
            Self::緑 => 色.with緑(成分),
            Self::青 => 色.with青(成分),
        }
    }
}
