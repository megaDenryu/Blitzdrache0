//! @explain @purpose @coupled @see 動物の箱: 動物1匹を、動物定義の外接箱へ Transform の軸ごとの大きさを掛け、Transform の回転で回して位置へ置いた箱として持つ値。選択の当たり判定と、重ね描きの層へ渡す簡易形状の面と縁取りの線に使う。
//! 面の色は `#7c3aed` であり、面ごとの明るさの比と縁取りは建物の箱と同じである(描き方は `箱の8つの角` が持つ)。エディターは動物のモデルを描かない。エディターが実行時アセットを読む場所がまだ決まっていないためである(判断9)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「動物」の6・7。

use blitz_chunk_editing_core::{三次元の回転, 動物定義, 動物定義の識別子, 軸ごとの大きさ, 配置情報のTransform};
use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域メートル;

use crate::光線と形の交差::回して置いた箱;
use crate::{箱の8つの角, 箱の面の色, 視線の光線, 配置情報の箱};

/// @explain 動物の箱とは、動物1匹の外接箱を Transform の大きさと回転と位置でワールドへ置いた、回して置いた箱のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 動物の箱(回して置いた箱);

impl M不変Data for 動物の箱 {}
impl MValueObject for 動物の箱 {}

impl 配置情報の箱 for 動物の箱 {
    type 定義 = 動物定義の識別子;
    type 回転 = 三次元の回転;
    type 大きさ = 軸ごとの大きさ;

    /// @external @explain sRGBの `#7c3aed` を不透明度0.78(8ビットで199)で重ねる。
    const 面の色: 箱の面の色 = 箱の面の色::from上面の赤緑青と不透明度([124, 58, 237, 199]);

    fn from_transformと定義(transform: 配置情報のTransform<三次元の回転, 軸ごとの大きさ>, 定義: 動物定義の識別子) -> Self {
        let 外接箱 = 動物定義::from識別子(定義).外接箱();
        Self(回して置いた箱::from_transformと外接箱(transform, 外接箱.最小の角(), 外接箱.最大の角()))
    }

    fn to8つの角(&self) -> 箱の8つの角 {
        self.0.to8つの角()
    }

    fn 光線が最初に当たる距離(&self, 光線: &視線の光線) -> Option<大域メートル> {
        self.0.光線が最初に当たる距離(光線)
    }
}
