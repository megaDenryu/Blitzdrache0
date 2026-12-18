//! @explain @see 画素の折れ線: シーンビューの矩形の中の画素の位置を順につないだ折れ線と、カーソルの画素から折れ線までの最短の距離。
//! 工程: 形。画素の位置の折れ線と、カーソルまでの最短の距離である。
//! ギズモの描く線と当たりは、この1つの折れ線から作る。描く線と当たりが食い違わないためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の8。

use blitz_design::{MValueObject, M不変Data};

use crate::シーンビューの中の画素の位置;

/// @explain 画素の折れ線とは、シーンビューの矩形の中の画素の位置を順につないだ折れ線のことである。点は1つ以上ある。
#[derive(Debug, Clone, PartialEq)]
pub struct 画素の折れ線 {
    点list: Vec<シーンビューの中の画素の位置>,
}

impl M不変Data for 画素の折れ線 {}
impl MValueObject for 画素の折れ線 {}

impl 画素の折れ線 {
    /// @explain 点listから作る。空のListは折れ線にならないため無い。
    pub fn from点list(点list: Vec<シーンビューの中の画素の位置>) -> Option<Self> {
        (!点list.is_empty()).then_some(Self { 点list })
    }

    pub fn 点list(&self) -> &[シーンビューの中の画素の位置] {
        &self.点list
    }

    /// @explain 順につなぐ点listを取り出す。描くための線へ、点listを写さずに渡すために使う。
    pub fn into点list(self) -> Vec<シーンビューの中の画素の位置> {
        self.点list
    }

    /// @explain カーソルの画素から折れ線までの最短の距離(物理画素の数)。点が1つなら、その点までの距離である。
    pub fn calc最短距離(&self, カーソル: シーンビューの中の画素の位置) -> f32 {
        match self.点list.as_slice() {
            [点] => カーソル.calc点までの画素数(*点),
            点list => 点list.windows(2).map(|組| カーソル.calc線分までの画素数(組[0], 組[1])).fold(f32::INFINITY, f32::min),
        }
    }
}
