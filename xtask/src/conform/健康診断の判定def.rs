//! 健康診断の判定とは、数が閾値に対してどの範囲にあるかを A判定・B判定・C判定・D判定の4つで表す値のことである。
//! A判定は閾値以下、B判定は閾値を超えて閾値の1.5倍以下、C判定は1.5倍を超えて2倍以下、D判定は2倍を超えるものである。
//! B判定とC判定は不合格ではなく、注意して見るべきことを示す。数から判定を決める比べ方は `判定の閾値def` が持つ。
//! 参照: `~/.claude/規約/コード/分割とコメント.md` の「100行を超えてよいかの判定」の条2。

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 健康診断の判定 {
    A判定,
    B判定,
    C判定,
    D判定,
}

impl 健康診断の判定 {
    /// B判定以上か。B判定以上のものを注意して見るものとして表示する。
    pub const fn 注意が要るか(self) -> bool {
        !matches!(self, Self::A判定)
    }

    /// 判定の記号。指標ごとの判定を括弧の中に書く表示が使う。
    pub const fn 記号(self) -> &'static str {
        match self {
            Self::A判定 => "A",
            Self::B判定 => "B",
            Self::C判定 => "C",
            Self::D判定 => "D",
        }
    }
}

impl fmt::Display for 健康診断の判定 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}判定", self.記号())
    }
}
