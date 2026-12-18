//! @explain @contract @see 形の識別子: 形の表の中で、形1つを指す整数。番号を発行するのは形の表を持つ側(プレハブ)であり、このクレートは発行しない。この型は値と順序だけを持つ。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約2。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @explain @contract 形の識別子とは、形の表の中で形1つを指す整数のことである。層の識別子は形ごとに発行するので、形をまたいで層を名指すときは、形の識別子と組にする。発行の規則(次に発行する識別子の持ち方・使い回さないこと)は、形の表を持つ側が持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 形の識別子(u32);

impl M不変Data for 形の識別子 {}
impl MValueObject for 形の識別子 {}
impl MEntityIdentifier for 形の識別子 {}

impl 形の識別子 {
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(&self) -> u32 {
        self.0
    }
}
