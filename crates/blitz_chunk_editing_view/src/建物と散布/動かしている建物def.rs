//! 動かしている建物: 建物をドラッグで動かしているあいだの、動かした建物の識別子と、動かした先の建物の Transform の組。建物のドラッグが作り、配置情報の表示の組が、その建物をファイルの位置でなく動かした先の Transform で描くために受け取る。
//! 配置情報の表示の組は、この値を建物の仮の Transform(`選んでいる配置情報のTransform`)へ変えて、ギズモのドラッグの間の仮の Transform と同じ描き方で描く。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「5.4 建物を動かす・回す」。

use blitz_chunk_editing_core::{大きさを持たない, 建物の識別子, 縦の軸まわりの回転, 選んでいる配置情報のTransform, 配置情報のTransform};
use blitz_design::{MValueObject, M不変Data};

/// 動かしている建物とは、ドラッグで動かしている建物の識別子と、動かした先の建物の Transform の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 動かしている建物 {
    識別子: 建物の識別子,
    動かした先: 配置情報のTransform<縦の軸まわりの回転, 大きさを持たない>,
}

impl M不変Data for 動かしている建物 {}
impl MValueObject for 動かしている建物 {}

impl 動かしている建物 {
    /// 動かしている建物の識別子と、動かした先の建物の Transform から作る。
    pub fn from識別子と動かした先(識別子: 建物の識別子, 動かした先: 配置情報のTransform<縦の軸まわりの回転, 大きさを持たない>) -> Self {
        Self { 識別子, 動かした先 }
    }

    /// 動かしている建物の識別子。
    pub fn 識別子(&self) -> &建物の識別子 {
        &self.識別子
    }

    /// 動かしている建物を、動かした先の Transform を持つ建物の仮の Transform にした値。
    pub fn into選んでいる配置情報のtransform(self) -> 選んでいる配置情報のTransform {
        選んでいる配置情報のTransform::建物(self.識別子, self.動かした先)
    }
}
