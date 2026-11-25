//! 容れ物で書く種類が塊に付ける識別子。種類が1つずつ増える番号で発行し、同じ識別子の塊は中身も同じであることを種類が守る。層3は中身を比べず、識別子だけで、件に新しく書く塊と目録が指す塊を決める。
//! 要約値(ハッシュ)を識別子にしないのは、Rust の標準の `Hasher` の値が版によって変わるためである。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」。

use blitz_design::{MValueObject, M不変Data};

/// 塊の識別子とは、容れ物で書く種類が塊に付ける、1つずつ増える番号のことである。同じ識別子の塊は中身も同じである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 塊の識別子(u64);

impl M不変Data for 塊の識別子 {}
impl MValueObject for 塊の識別子 {}

impl 塊の識別子 {
    /// 番号から作る。種類は、前に発行したどの番号とも違う番号で作る。
    pub const fn from番号(番号: u64) -> Self {
        Self(番号)
    }

    /// 番号。容れ物のファイルへ書く値である。
    pub const fn 番号(&self) -> u64 {
        self.0
    }
}
