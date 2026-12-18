//! @explain @see 操作の履歴の項目1つが、ファイルの今の値と共有せずに保持しうる値のバイト数。道具のコアが `編集できるファイル::calc履歴の項目の大きさ` で数え、操作の履歴が和を計算する。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断8」。

use std::ops::{Add, Sub};

use blitz_design::{MValueObject, M不変Data};

/// @explain 履歴の項目の大きさとは、操作の履歴の項目(またはその和、またはその和の上限)が、ファイルの今の値と共有せずに保持しうる値のバイト数のことである。既定は0である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct 履歴の項目の大きさ(u64);

impl M不変Data for 履歴の項目の大きさ {}
impl MValueObject for 履歴の項目の大きさ {}

impl 履歴の項目の大きさ {
    /// @explain バイト数から作る。`編集できるファイル::履歴に持てる大きさ` の定数の中でも作れる。
    pub const fn fromバイト数(バイト数: u64) -> Self {
        Self(バイト数)
    }

    pub fn バイト数(&self) -> u64 {
        self.0
    }
}

impl Add for 履歴の項目の大きさ {
    type Output = Self;

    // @explain @contract 和が u64 を超えるのは、項目の大きさの数え方の間違いである(メモリに載る値のバイト数は u64 に収まる)。
    fn add(self, 他: Self) -> Self {
        match self.0.checked_add(他.0) {
            Some(和) => Self(和),
            None => panic!("履歴の項目の大きさの和 {} と {} が u64 を超えた。道具のコアの項目の大きさの数え方が破れた", self.0, 他.0),
        }
    }
}

impl Sub for 履歴の項目の大きさ {
    type Output = Self;

    // @explain @contract 和から、和に含めた項目の大きさを引く。引く側が大きいのは勘定の間違いである。
    fn sub(self, 他: Self) -> Self {
        match self.0.checked_sub(他.0) {
            Some(差) => Self(差),
            None => panic!("履歴の項目の大きさの和 {} から、和に含めていない大きさ {} を引こうとした。操作の履歴の大きさの勘定が破れた", self.0, 他.0),
        }
    }
}
