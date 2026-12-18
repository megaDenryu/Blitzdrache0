//! @explain ぼかしを付けた台形。

use blitz_art_nouveau_ornament::幾何::{ずれ, 点};
use blitz_design::{MValueObject, M不変Data};

use super::{四角形, 図形の頂点};

// @explain @contract ぼかしを付けた台形とは、塗る台形の4つの角と、左右の辺の外に付ける縁のぼかしの外へのずれのことである。
// 台形と左右のぼかしの四角形は角の頂点を共有するので、8つの頂点と3つの四角形(6つの三角形)でメッシュへ足せる。頂点の順は、角の左上・右上・右下・左下、続けて同じ順の外側の4点である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ぼかしを付けた台形 {
    角list: [点; 4],      // 左上・右上・右下・左下
    左の外へのずれ: ずれ, // 左の辺から塗らない側へ向かう、長さがぼかしの幅のずれ
    右の外へのずれ: ずれ, // 右の辺から塗らない側へ向かう、長さがぼかしの幅のずれ
}

impl M不変Data for ぼかしを付けた台形 {}
impl MValueObject for ぼかしを付けた台形 {}

// @explain 3つの四角形の頂点の番号。台形、左のぼかし(左上から左下へ)、右のぼかし(右上から右下へ)の順。最初の頂点から扇に分けると、ぼかしの三角形は内側の2点と外側の点を結ぶ。
const 四角形の頂点の番号LIST: [[usize; 4]; 3] = [[0, 1, 2, 3], [0, 3, 7, 4], [1, 2, 6, 5]];

impl ぼかしを付けた台形 {
    pub(super) const fn from角listとずれ(角list: [点; 4], 左の外へのずれ: ずれ, 右の外へのずれ: ずれ) -> Self {
        Self {
            角list, 左の外へのずれ, 右の外へのずれ
        }
    }

    // @explain 共有する8つの頂点。角の4点(ぼかしの濃さ1)と、左の角は左へ、右の角は右へずらした外側の4点(ぼかしの濃さ0)。
    pub(super) fn calc頂点list(&self) -> [図形の頂点; 8] {
        let [左上, 右上, 右下, 左下] = self.角list;
        [
            図形の頂点::from内側の点(左上),
            図形の頂点::from内側の点(右上),
            図形の頂点::from内側の点(右下),
            図形の頂点::from内側の点(左下),
            図形の頂点::fromぼかしの外側の点(左上 + self.左の外へのずれ),
            図形の頂点::fromぼかしの外側の点(右上 + self.右の外へのずれ),
            図形の頂点::fromぼかしの外側の点(右下 + self.右の外へのずれ),
            図形の頂点::fromぼかしの外側の点(左下 + self.左の外へのずれ),
        ]
    }

    // @explain 3つの四角形の、calc頂点list の中の番号。
    pub(super) const fn 四角形の頂点の番号list() -> [[usize; 4]; 3] {
        四角形の頂点の番号LIST
    }

    // @explain 頂点を共有しない3つの四角形。切り抜きとグラデーションで、四角形を1つずつ扱うときに使う。
    pub(super) fn calc四角形list(&self) -> [四角形; 3] {
        let 頂点list = self.calc頂点list();
        四角形の頂点の番号LIST.map(|番号list| 番号list.map(|番号| 頂点list[番号]))
    }
}
