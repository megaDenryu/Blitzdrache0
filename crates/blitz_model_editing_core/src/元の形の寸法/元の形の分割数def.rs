//! @explain @contract 元の形の分割数: 元の形の1つの向きを等分する数。下限は型引数で持ち、上限は64である。

use std::num::NonZeroU8;

use blitz_design::{MValueObject, M不変Data};

use crate::{元の形の分割数の生成Error, 既約分数, 既約分数の区間};

const 分割数の上限: u8 = 64;

/// @proof @contract @purpose 元の形の分割数とは、元の形の1つの向き(箱の軸・円柱の周や高さ・球の経度や緯度・平面の軸)を等分する数のことである。型引数の下限以上64以下であり、作るときに範囲を検査する。
/// 下限は向きごとに違う。周を2つ以下に分けた円柱と、緯度を1つにした球は、面がつぶれて形にならないためである。上限は、頂点と面の数を抑え、目盛りの比を `u8` の既約分数で表すために置く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 元の形の分割数<const 下限: u8>(NonZeroU8);

/// @proof @contract 周の分割数とは、円柱の周と球の経度を等分する数のことである。3以上64以下である。
pub type 周の分割数 = 元の形の分割数<3>;

/// @proof @contract 緯度の分割数とは、球の南の極から北の極までを等分する数のことである。2以上64以下である。
pub type 緯度の分割数 = 元の形の分割数<2>;

impl<const 下限: u8> M不変Data for 元の形の分割数<下限> {}
impl<const 下限: u8> MValueObject for 元の形の分割数<下限> {}

impl<const 下限: u8> 元の形の分割数<下限> {
    pub const 最小: Self = Self::from範囲内の数(下限);

    // @contract @explain 範囲内と分かっている数から作る。前提: 数は下限以上64以下で、下限は1以上である。形ごとの既定の分割数に使う。`const fn` であり、前提が破れると panic する。定数式の中で呼べばコンパイルエラーになり、実行時の呼び出しでは実行時に panic する。
    pub(crate) const fn from範囲内の数(数: u8) -> Self {
        assert!(下限 <= 数 && 数 <= 分割数の上限, "元の形の分割数の既定の値は、下限以上64以下でなければならない");
        match NonZeroU8::new(数) {
            Some(数) => Self(数),
            None => panic!("元の形の分割数の下限は1以上でなければならない"),
        }
    }

    /// @contract @explain 数が下限以上64以下であることを検査して、分割数を作る。
    pub fn try_from数(数: u32) -> Result<Self, 元の形の分割数の生成Error> {
        let 範囲内の数 = u8::try_from(数).ok().filter(|値| 下限 <= *値 && *値 <= 分割数の上限);
        範囲内の数.and_then(NonZeroU8::new).map(Self).ok_or(元の形の分割数の生成Error::範囲の外 { 数, 下限 })
    }

    /// @contract @explain 分割する数。下限以上64以下である。
    pub fn 数(&self) -> u8 {
        self.0.get()
    }

    // @explain 目盛り(0から分割数まで)の、その向きにおける位置の比。
    pub(crate) fn calc目盛りの比(&self, 目盛り: u8) -> 既約分数 {
        match 既約分数::try_from分子と分母(目盛り, self.0) {
            Ok(比) => 比,
            Err(理由) => panic!("目盛りは0から分割数までなので、比は0以上1以下のはずである(破れたのはバグである): {理由}"),
        }
    }

    // @explain 分割の添字(0から数える)の目盛りから、次の目盛りまでの区間。
    pub(crate) fn calc分割区間(&self, 分割の添字: u8) -> 既約分数の区間 {
        既約分数の区間::from始まりと終わり(self.calc目盛りの比(分割の添字), self.calc目盛りの比(分割の添字 + 1))
    }
}
