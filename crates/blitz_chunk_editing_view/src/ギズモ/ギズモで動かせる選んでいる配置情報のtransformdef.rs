//! ギズモで動かせる選んでいる配置情報のTransform: 選んでいる配置情報のTransform(種類ごとの回転と大きさの型のまま持つ)へ、ギズモの取っ手の並びを求める振り分けと、ギズモの操作量を当てる振り分け。
//! 振り分けは `配置情報の種類の一覧を渡す!` に `ギズモで動かせる選んでいる配置情報のtransformを実装する!` を渡して生成する。種類の一覧の正本は層5のコアの1か所であり、種類を足すと振り分けもそこから生成される。種類が選んだ回転と大きさの型は `ギズモで回せる回転`・`ギズモで変えられる大きさ` を実装していなければならず、実装を忘れるとコンパイルが止まる。
//! 注意: `macro_rules!` の本体と規則の展開を角括弧で囲む。`cargo xtask conform` の検査は波括弧の入れ子で項目の位置を数えるため、層5のコアの種類の一覧のマクロと同じ書き方にそろえる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「種類ごとの配置情報格納先と拡張」の4と「ギズモ」の3。

use blitz_chunk_editing_core::{選んでいる配置情報のTransform, 配置情報のTransform};
use blitz_editor_core::座標軸;
use blitz_editor_view::{ギズモの取っ手, ギズモの操作Kind, ギズモの操作量};

use super::{ギズモで回せる回転, ギズモで変えられる大きさ, 配置情報のTransformへ当てられるギズモの操作量};

/// ギズモで動かせる選んでいる配置情報のTransformとは、ギズモの操作の種類の取っ手の並びと、操作量を当てた新しいTransformを答える、選んでいる配置情報のTransformのことである。
pub trait ギズモで動かせる選んでいる配置情報のTransform: Sized {
    /// ギズモの操作の種類の取っ手の並び。回転と大きさの型が決める。
    fn calcギズモの取っ手list(&self, 種類: ギズモの操作Kind) -> Vec<ギズモの取っ手>;

    /// ギズモの操作量を当てた新しいTransform。回転や大きさの型がその軸の取っ手を持たないか、結果が値にならなければ無い。
    fn applyギズモの操作量(&self, 操作量: &ギズモの操作量) -> Option<Self>;
}

// 種類の一覧を受け取り、選んでいる配置情報のTransformへの振り分けを生成する。`配置情報の種類の一覧を渡す!` だけが呼ぶ。
macro_rules! ギズモで動かせる選んでいる配置情報のtransformを実装する [
    ($($種類:ident => { 識別子: $識別子:ty, 回転: $回転:ty, 大きさ: $大きさ:ty, 格納先: $格納先:path, 格納先の型: $格納先の型:ty })+) => [
        impl ギズモで動かせる選んでいる配置情報のTransform for 選んでいる配置情報のTransform {
            fn calcギズモの取っ手list(&self, 種類: ギズモの操作Kind) -> Vec<ギズモの取っ手> {
                match self {
                    $(Self::$種類(_, transform) => calc取っ手list(種類, transform),)+
                }
            }

            fn applyギズモの操作量(&self, 操作量: &ギズモの操作量) -> Option<Self> {
                match self {
                    $(Self::$種類(識別子, transform) => 操作量.apply操作量(*transform).map(|新しい| Self::$種類(識別子.clone(), 新しい)),)+
                }
            }
        }
    ];
];

blitz_chunk_editing_core::配置情報の種類の一覧を渡す!(ギズモで動かせる選んでいる配置情報のtransformを実装する);

// Transformの回転と大きさの型が決める、ギズモの操作の種類の取っ手の並び。動かすは3つの軸の矢印、回すは回転の型の輪、大きさを変えるは大きさの型の線である。
fn calc取っ手list<回転: ギズモで回せる回転, 大きさ: ギズモで変えられる大きさ>(種類: ギズモの操作Kind, transform: &配置情報のTransform<回転, 大きさ>) -> Vec<ギズモの取っ手> {
    let 軸list: &[座標軸] = match 種類 {
        ギズモの操作Kind::動かす => &座標軸::全部,
        ギズモの操作Kind::回す => transform.回転().輪の軸list(),
        ギズモの操作Kind::大きさを変える => transform.大きさ().線の軸list(),
    };
    軸list.iter().map(|軸| ギズモの取っ手::new(種類, *軸)).collect()
}
