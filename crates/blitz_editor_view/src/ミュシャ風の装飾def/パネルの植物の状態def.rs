//! @explain パネルの植物の状態。1つのパネルの植物を、場面・絵の控え・描けなくなった理由として持つ。

use blitz_art_nouveau_ornament::植物::場面の配置Error;
use blitz_art_nouveau_ornament_egui::植物の絵の控え::{植物の絵の控え, 植物の絵の注文};
use blitz_art_nouveau_ornament_egui::装飾の図形::{画素の倍率, 装飾の図形};

use super::描画1回の状態def::描画1回の状態;
use super::植物を置く場面def::植物を置く場面;
use super::植物を置ける空きdef::植物を置ける空き;
use super::飾りの矩形にする::飾りの矩形にする;
use crate::パネルの番号;

/// @explain @contract パネルの植物の状態とは、植物を置くパネル1つの、場面と、その場面の定義から作った植物の絵の控えと、場面の定義が配置できなかった理由のことである。
/// 場面の定義のエラーは区画の大きさに依らないので、最初のエラーを持った後は描かない。区画の大きさで決まるエラーは持たず、次の描画でまた試す。
#[derive(Debug)]
pub(super) struct パネルの植物の状態 {
    場面: 植物を置く場面,
    絵の控え: 植物の絵の控え,
    定義のエラー: Option<場面の配置Error>,
}

impl パネルの植物の状態 {
    /// @explain 植物を置くパネルなら状態を作り、置かないパネルなら None を返す。
    pub(super) fn fromパネル(パネル: &パネルの番号) -> Option<Self> {
        植物を置く場面::fromパネル(パネル).map(|場面| Self {
            場面,
            絵の控え: 植物の絵の控え::from定義(場面.to場面の定義()),
            定義のエラー: None,
        })
    }

    /// @explain @contract パネルの中身の下の空きに描く植物の図形。空きが小さすぎて区画を取れないときと、定義のエラーで描かないときと、この描画だけ配置できないときは None を返す。
    pub(super) fn calc図形(&mut self, 空き: &植物を置ける空き, 倍率: 画素の倍率, 状態: &描画1回の状態) -> Option<装飾の図形> {
        if self.定義のエラー.is_some() {
            return None;
        }
        let 区画 = 飾りの矩形にする(self.場面.calc植物の区画(空き)?);
        let 注文 = 植物の絵の注文::from区画の位置と大きさ(区画.左上(), 区画.幅と高さ(), 倍率, self.場面.成長の割合(状態.成長度()), 状態.揺れ());
        match self.絵の控え.try_calc図形(&注文) {
            Ok(図形) => Some(図形),
            Err(エラー) => {
                self.定義のエラーなら持つ(エラー);
                None
            }
        }
    }

    // @explain @contract 付け先のエラーは場面の定義のエラーなので、1回だけログに出して持つ。基準の長さが使えないエラーは区画の大きさで決まるので、ログに出さず持たない。
    fn 定義のエラーなら持つ(&mut self, エラー: 場面の配置Error) {
        match エラー {
            場面の配置Error::付け先の茎が無い(_) | 場面の配置Error::付け先が空 => {
                log::error!("[blitz_editor] 植物の場面 {:?} の定義を配置できない: {エラー}", self.場面);
                self.定義のエラー = Some(エラー);
            }
            場面の配置Error::基準の長さが使えない => {}
        }
    }
}
