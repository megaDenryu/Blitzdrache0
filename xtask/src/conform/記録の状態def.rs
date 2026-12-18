//! @explain @contract @coupled @see 記録の状態とは、注意して見るファイルか型に対する経過観察の記録の有無と有効かどうかを、記録した数と共に表す値のことである。
//! 記録なしは記録が無いこと、経過観察中は記録があって今の数がどれも記録した数以下であること、記録が切れたは記録があって今の数のどれかが記録した数より増えたことである。数が減ったときは何も言わない。
//! 記録なしは記録した数を持たず、経過観察中と記録が切れたは記録した数を持つ。記録なしなのに記録した数がある組は作れない。
//! 状態を判定するのは、行数の経過観察と型の分量の経過観察である。この型は判定された値と、その表示を持つ。記録した数の型は、行数なら行数、型の分量なら表示の形へ写した文字列である。
//! 参照: `_doc/設計/行数と型の分量の経過観察の実装の設計.md` の 2.3。

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 記録の状態<記録した数> {
    記録なし,
    経過観察中(記録した数),
    記録が切れた(記録した数),
}

/// @explain 記録の状態から記録した数を除いた、状態の名前だけの値。数えるときと並べるときに使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 記録の状態Kind {
    記録なし,
    経過観察中,
    記録が切れた,
}

impl<記録した数> 記録の状態<記録した数> {
    pub const fn 種類(&self) -> 記録の状態Kind {
        match self {
            Self::記録なし => 記録の状態Kind::記録なし,
            Self::経過観察中(_) => 記録の状態Kind::経過観察中,
            Self::記録が切れた(_) => 記録の状態Kind::記録が切れた,
        }
    }

    /// @explain @contract 状態の名前に、記録した数を括弧で添えた文字列。記録なしは記録した数を持たないので、名前だけになる。
    pub fn to記録数付き文字列(&self, 記録した数の表示: impl FnOnce(&記録した数) -> String) -> String {
        match self {
            Self::記録なし => self.種類().to_string(),
            Self::経過観察中(数) | Self::記録が切れた(数) => format!("{}(記録は{})", self.種類(), 記録した数の表示(数)),
        }
    }
}

impl 記録の状態Kind {
    /// @contract 分析のやり直しが要るか。記録なしと記録が切れたは要り、経過観察中は要らない。
    pub const fn 見直しが要るか(self) -> bool {
        !matches!(self, Self::経過観察中)
    }

    /// @contract 同じ塊の中で表示する順位。記録が切れたを先、記録なしをその次、経過観察中を最後にする。
    pub const fn 表示の順位(self) -> u8 {
        match self {
            Self::記録が切れた => 0,
            Self::記録なし => 1,
            Self::経過観察中 => 2,
        }
    }
}

impl fmt::Display for 記録の状態Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::記録なし => "記録なし",
            Self::経過観察中 => "経過観察中",
            Self::記録が切れた => "記録が切れた",
        })
    }
}
