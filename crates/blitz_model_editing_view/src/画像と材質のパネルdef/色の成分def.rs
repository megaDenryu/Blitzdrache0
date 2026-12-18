//! @explain @purpose 色の成分: 画像と材質のパネルの色の欄(空の画像の色・材質の基本色)が、赤・緑・青のどの成分の欄かを見分ける、画面の値。
//! 数の欄を成分ごとに3つ並べるため、欄の識別子へ成分を持たせる。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 色の成分 {
    赤,
    緑,
    青,
}

impl M不変Data for 色の成分 {}
impl MValueObject for 色の成分 {}

impl 色の成分 {
    /// @explain @purpose 赤・緑・青の順に並べた全部の成分。欄を並べる順に使う。
    pub(crate) const 全部: [色の成分; 3] = [Self::赤, Self::緑, Self::青];

    pub(crate) fn 表記(self) -> &'static str {
        match self {
            Self::赤 => "赤",
            Self::緑 => "緑",
            Self::青 => "青",
        }
    }

    pub(crate) fn 添字(self) -> usize {
        match self {
            Self::赤 => 0,
            Self::緑 => 1,
            Self::青 => 2,
        }
    }
}
