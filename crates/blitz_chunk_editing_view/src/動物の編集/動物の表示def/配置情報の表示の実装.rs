//! 動物の表示の、配置情報の表示のトレイトの実装。動物の箱の通常の絵と、仮の Transform で置き直した箱の絵と、それらを囲む箱を答え、持ち主の道具は動物の道具である。動物はチャンクに属さないため、選んでも編集中のチャンクを替えない(既定の実装のまま)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「種類ごとの配置情報置き場と拡張」の5と「動物」の7。

use blitz_chunk_editing_core::{三次元の回転, 動物の識別子, 軸ごとの大きさ, 配置情報のTransform};
use blitz_editor_view::道具の名乗り;
use blitz_engine::世界の境界箱;

use super::super::{動物の名乗り, 動物の箱};
use super::動物の表示;
use crate::{配置情報の表示, 重ね描きの集め先};

impl 配置情報の表示 for 動物の表示 {
    type 識別子 = 動物の識別子;
    type 回転 = 三次元の回転;
    type 大きさ = 軸ごとの大きさ;

    const 持ち主の道具の名乗り: 道具の名乗り = 動物の名乗り;

    fn 通常の絵を重ね描きへ足す(&self, 集め先: &mut 重ね描きの集め先, 選んでいる: Option<&動物の識別子>, 描かない: Option<&動物の識別子>) -> bool {
        self.iter描く動物(描かない)
            .fold(true, |全部を足せたか, 動物| 動物.箱.収まれば重ね描きへ足す(選んでいる == Some(&動物.識別子), 集め先) && 全部を足せたか)
    }

    fn 仮のtransformで重ね描きへ足す(&self, 集め先: &mut 重ね描きの集め先, 識別子: &動物の識別子, transform: 配置情報のTransform<三次元の回転, 軸ごとの大きさ>, 選んでいるか: bool) -> bool {
        self.find表示している動物(識別子).is_none_or(|動物| 動物の箱::from_transformと定義(transform, 動物.定義).収まれば重ね描きへ足す(選んでいるか, 集め先))
    }

    fn 通常の絵を囲む箱(&self, 描かない: Option<&動物の識別子>) -> Option<世界の境界箱> {
        世界の境界箱::from箱の並び(self.iter描く動物(描かない).map(|動物| 動物.箱.calc角を囲む世界の境界箱()))
    }

    fn 仮のtransformの絵を囲む箱(&self, 識別子: &動物の識別子, transform: 配置情報のTransform<三次元の回転, 軸ごとの大きさ>) -> Option<世界の境界箱> {
        self.find表示している動物(識別子).map(|動物| 動物の箱::from_transformと定義(transform, 動物.定義).calc角を囲む世界の境界箱())
    }
}
