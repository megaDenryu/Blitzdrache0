//! @explain @contract @purpose 欄の番号: インスペクターの欄が持つ、並びの中の位置を指す0から始まる番号。層4が所有する値であり、世界実行の見せる番号を層4へ持ち込まない。
//! 数の欄(倍精度の数)との行き来はこの型が持つ。数の欄は u32 の範囲までの番号しか表さない。ワークスペースが数値の `as` キャストを禁じているため、倍精度から整数へはビットの重みを大きい側から差し引いて組み立てる。

use blitz_design::{MValueObject, M不変Data};

use crate::欄の数値;

/// @explain 欄の番号とは、インスペクターの欄が持つ、並びの中の位置を指す、0から始まる番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 欄の番号(usize);

impl M不変Data for 欄の番号 {}
impl MValueObject for 欄の番号 {}

impl 欄の番号 {
    /// @explain 0から始まる添字から作る。
    pub fn from添字(添字: usize) -> Self {
        Self(添字)
    }

    /// @explain @contract 数の欄が確定した倍精度の値から作る。最も近い整数へ丸め、負の値と非数は0へ、u32の範囲を超える値はu32の最大へ寄せる。
    pub fn from数の欄の値(値: f64) -> Self {
        if 値.is_nan() || 値 <= 0.0 {
            return Self(0);
        }
        let mut 残り = 値.round().min(f64::from(u32::MAX));
        let mut 整数 = 0_u32;
        for ビット in (0_u32..32).rev() {
            let 重み = 1_u32 << ビット;
            if 残り >= f64::from(重み) {
                整数 |= 重み;
                残り -= f64::from(重み);
            }
        }
        Self(usize::try_from(整数).unwrap_or(usize::MAX))
    }

    /// @explain 0から始まる添字。
    pub fn 添字(self) -> usize {
        self.0
    }

    /// @explain @contract 数の欄に出す欄の数値。下限は0、上限はu32の最大であり、u32の範囲を超える番号はu32の最大で表す。
    pub fn to数の欄の数値(self) -> 欄の数値 {
        let 数 = 欄の数値::new(f64::from(u32::try_from(self.0).unwrap_or(u32::MAX)));
        match 数.try_with下限(0.0).and_then(|下限つき| 下限つき.try_with上限(f64::from(u32::MAX))) {
            Ok(上下限つき) => 上下限つき,
            // @contract @explain 下限0と上限u32の最大は、どちらも数であり下限が上限以下のため、置き換えは失敗しない。到達したら、この型の不変条件の破れである。
            Err(エラー) => unreachable!("欄の番号の数の欄の範囲(0からu32の最大)を置き換えられなかった: {エラー}"),
        }
    }
}
