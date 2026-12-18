//! @explain @contract @coupled @see ゲームオブジェクトの識別子: プレハブ構造の中で、ゲームオブジェクト1つを指す整数。番号を発行するのは木であり、消した番号を使い回さない。この型は値と順序だけを持つ。
//! 目録のクレートの `ゲームオブジェクトを指す値`(参照の欄の値)との変換も、この型が持つ(契約B1)。目録のクレートはプレハブのコアを知らないので、番号を u32 で持つ。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断2、`_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B1。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};
use blitz_game_catalog::{ゲームオブジェクトの識別子の番号, ゲームオブジェクトを指す値};

/// @proof @contract ゲームオブジェクトの識別子とは、プレハブ構造の中でゲームオブジェクト1つを指す整数のことである。根は0である。木が次に発行する番号を持ち、消した番号を使い回さない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct ゲームオブジェクトの識別子(u32);

impl M不変Data for ゲームオブジェクトの識別子 {}
impl MValueObject for ゲームオブジェクトの識別子 {}
impl MEntityIdentifier for ゲームオブジェクトの識別子 {}

impl ゲームオブジェクトの識別子 {
    /// @contract 根のゲームオブジェクトの識別子。根はどのプレハブにも1つだけあり、消せない。
    pub const 根: Self = Self(0);

    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    pub const fn 番号(&self) -> u32 {
        self.0
    }

    /// @explain 参照の欄の値が同じファイルの中のゲームオブジェクトを指すなら、その識別子。第9段階で足す、インスタンスの中を指す値なら None を返す。
    pub fn from同じファイルの中を指す値(指す値: &ゲームオブジェクトを指す値) -> Option<Self> {
        match 指す値 {
            ゲームオブジェクトを指す値::同じファイルの中(番号) => Some(Self(番号.番号())),
        }
    }

    pub fn to同じファイルの中を指す値(&self) -> ゲームオブジェクトを指す値 {
        ゲームオブジェクトを指す値::同じファイルの中(ゲームオブジェクトの識別子の番号::from番号(self.0))
    }

    // @explain この識別子の番号に指定した数を足した識別子。番号が u32 の上限を超えるなら None を返す。
    pub(crate) fn calc番号を進めた識別子(&self, 進める数: u32) -> Option<Self> {
        self.0.checked_add(進める数).map(Self)
    }
}
