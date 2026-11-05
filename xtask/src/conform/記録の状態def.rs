//! 記録の状態とは、注意して見るファイルか型に対する経過観察の記録の有無と有効かを表す値のことである。
//! 記録なしは記録が無いこと、経過観察中は記録があって今の数がどれも記録した数以下であること、記録が切れたは記録があって今の数のどれかが記録した数より増えたことである。数が減ったときは何も言わない。
//! 参照: `_doc/設計/行数と型の分量の経過観察の実装の設計.md` の 2.3。

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 記録の状態 {
    記録なし,
    経過観察中,
    記録が切れた,
}

impl 記録の状態 {
    /// 分析のやり直しが要るか。記録なしと記録が切れたは要り、経過観察中は要らない。
    pub const fn 見直しが要るか(self) -> bool {
        !matches!(self, Self::経過観察中)
    }

    /// 同じ塊の中で表示する順位。記録が切れたを先、記録なしをその次、経過観察中を最後にする。
    pub const fn 表示の順位(self) -> u8 {
        match self {
            Self::記録が切れた => 0,
            Self::記録なし => 1,
            Self::経過観察中 => 2,
        }
    }
}

impl fmt::Display for 記録の状態 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::記録なし => "記録なし",
            Self::経過観察中 => "経過観察中",
            Self::記録が切れた => "記録が切れた",
        })
    }
}
