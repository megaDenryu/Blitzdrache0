//! 開いているシーンビューの様子: シーンビュー4つのフレームの観測結果が、開いているシーンビューごとに、描き方と映し方とカメラの様子と、そのフレームの描画入力に置いた様子を写して持つ値。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::シーンビューの番号;
use blitz_math::ラジアン;
use blitz_render::{シーンを描く矩形, 描き方Kind, 映し方Kind, 視点の3Dの絵の結末};

use super::シーンビューのカメラの様子def::シーンビューのカメラの様子;
use super::シーンビューの配線の観測def::シーンビューの配線の観測;
use super::視点ごとの名前の並びdef::置いた順の位置;

// 水平に見るとみなす俯角の大きさの上限。平行投影の横からの向きは俯角0度で向き、真上の向き(90度)と取り違えないための約3度の幅である。`ラジアン::new` が const でないため関数で返す。
fn 水平とみなす俯角の上限() -> ラジアン {
    ラジアン::new(0.05)
}

/// 置いた様子とは、シーンビューを置いた描画入力の中の位置と、そのフレームの3Dの絵の結末と、描いた矩形(欄が無ければ無い)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 置いた様子 {
    置いた順の位置: 置いた順の位置,
    結末: 視点の3Dの絵の結末,
    矩形: Option<シーンを描く矩形>,
}

impl M不変Data for 置いた様子 {}
impl MValueObject for 置いた様子 {}

impl 置いた様子 {
    pub(crate) fn new(置いた順の位置: 置いた順の位置, 結末: 視点の3Dの絵の結末, 矩形: Option<シーンを描く矩形>) -> Self {
        Self { 置いた順の位置, 結末, 矩形 }
    }

    pub(crate) fn 置いた順の位置(&self) -> 置いた順の位置 {
        self.置いた順の位置
    }

    /// そのフレームで3Dを描き直したか。
    pub(crate) fn 描き直したか(&self) -> bool {
        self.結末 == 視点の3Dの絵の結末::描き直した
    }

    /// そのフレームで残しておいた3Dの絵を使ったか。
    pub(crate) fn 残しておいた絵を使ったか(&self) -> bool {
        self.結末 == 視点の3Dの絵の結末::残しておいた絵を使った
    }

    pub(crate) fn 矩形(&self) -> Option<シーンを描く矩形> {
        self.矩形
    }
}

/// 開いているシーンビューの様子とは、開いているシーンビューの番号と、今の描き方と映し方と、カメラの様子と、そのフレームの描画入力に置いた様子(置かなければ無い)と、視点の履歴の記録先と世界の境界箱の観測(写していなければ無い)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 開いているシーンビューの様子 {
    番号: シーンビューの番号,
    描き方: 描き方Kind,
    映し方: 映し方Kind,
    カメラ: シーンビューのカメラの様子,
    置いた: Option<置いた様子>,
    配線: Option<シーンビューの配線の観測>, // 観測していなければ無い
}

impl M不変Data for 開いているシーンビューの様子 {}
impl MValueObject for 開いているシーンビューの様子 {}

impl 開いているシーンビューの様子 {
    pub(crate) fn new(番号: シーンビューの番号, 描き方: 描き方Kind, 映し方: 映し方Kind, カメラ: シーンビューのカメラの様子, 置いた: Option<置いた様子>) -> Self {
        Self {
            番号,
            描き方,
            映し方,
            カメラ,
            置いた,
            配線: None,
        }
    }

    /// 配線の観測を置き換えた値。
    pub(crate) fn with配線(self, 配線: シーンビューの配線の観測) -> Self {
        Self { 配線: Some(配線), ..self }
    }

    /// 視点の履歴の記録先と世界の境界箱の観測。組み立てが写していなければ無い。
    pub(crate) fn 配線(&self) -> Option<シーンビューの配線の観測> {
        self.配線
    }

    pub(crate) fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }

    pub(crate) fn 描き方(&self) -> 描き方Kind {
        self.描き方
    }

    pub(crate) fn 映し方(&self) -> 映し方Kind {
        self.映し方
    }

    pub(crate) fn カメラ(&self) -> シーンビューのカメラの様子 {
        self.カメラ
    }

    pub(crate) fn 置いた(&self) -> Option<置いた様子> {
        self.置いた
    }

    /// そのフレームの描画入力に置き、3Dを描き直したか。
    pub(crate) fn 置いて描き直したか(&self) -> bool {
        self.置いた.is_some_and(|置いた| 置いた.描き直したか())
    }

    /// 平行投影で、俯角の大きさが水平とみなす上限より小さいか。
    pub(crate) fn 水平に見る平行投影か(&self) -> bool {
        let (上限, 俯角) = (水平とみなす俯角の上限(), self.カメラ.俯角());
        self.映し方 == 映し方Kind::平行投影 && 俯角 < 上限 && 俯角 > ラジアン::default() - 上限
    }
}
