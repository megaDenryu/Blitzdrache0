//! @explain 材質の識別子: モデルの材質Mapが発行する、材質1つを指す整数。発行の規則(次に発行する識別子の持ち方・使い回さないこと)は材質Mapが持ち、この型は値と順序だけを持つ。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @explain @contract @purpose @see 材質の識別子とは、モデルの材質Mapが発行する、材質1つを指す整数のことである。消した材質の識別子は使い回さない。
/// ファイルから読む値なので、ハッシュの鍵のトレイト `識別子の鍵` を実装しない。この識別子を鍵にする表は `BTreeMap` にする(境目の契約の設計の判断16)。既定の値は、空の材質Mapが最初に発行する番号0である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct 材質の識別子(u32);

impl M不変Data for 材質の識別子 {}
impl MValueObject for 材質の識別子 {}
impl MEntityIdentifier for 材質の識別子 {}

impl 材質の識別子 {
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(&self) -> u32 {
        self.0
    }

    // @explain @contract 次に発行する材質の識別子。前提: 番号が u32 の上限でない(材質を足す確認が、次の識別子が上限に達する材質を断る)。
    #[must_use]
    pub(crate) fn calc次の識別子(&self) -> Self {
        match self.0.checked_add(1) {
            Some(次の番号) => Self(次の番号),
            None => panic!("材質の識別子の番号が u32 の上限に達しており、次の識別子を発行できない。材質を足す確認が上限を断る不変条件が破れている"),
        }
    }
}
