//! 判定の段とは、数が閾値に対してどの帯にあるかを A・B・C・D の4つで表す値のことである。
//! A は閾値以下、B は閾値を超えて閾値の1.5倍以下、C は1.5倍を超えて2倍以下、D は2倍を超えるものである。
//! B と C は不合格ではなく、注意して見るべきことを示す。数から段を決める比べ方は `段の閾値def` が持つ。
//! 参照: `~/.claude/規約/コード/分割とコメント.md` の「100行を超えてよいかの判定」の条2。

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 判定の段 {
    A判定,
    B判定,
    C判定,
    D判定,
}

impl 判定の段 {
    /// 段が B 以上か。B 以上のものを注意して見るものとして表示する。
    pub const fn 注意が要るか(self) -> bool {
        !matches!(self, Self::A判定)
    }

    /// 段の記号。指標ごとの段を括弧の中に書く表示が使う。
    pub const fn 記号(self) -> &'static str {
        match self {
            Self::A判定 => "A",
            Self::B判定 => "B",
            Self::C判定 => "C",
            Self::D判定 => "D",
        }
    }
}

impl fmt::Display for 判定の段 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}判定", self.記号())
    }
}
