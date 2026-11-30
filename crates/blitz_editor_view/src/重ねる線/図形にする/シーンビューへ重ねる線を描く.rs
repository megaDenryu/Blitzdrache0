//! シーンビューへ重ねる線を描く: 重ねる線を、egui のブラシでシーンビューの欄の矩形の上へ描く局面。
//! 工程: 図形にする。重ねる線を egui の図形へ変えてペインターへ足す。線の太さと色の対応(見た目の値)も、このファイルが持つ。
//! 線の色の値のうち軸の3色(`#ef4444`・`#22c55e`・`#3b82f6`)は、「配置情報の約束」の「ギズモ」の2が決める。白と橙は、層6が骨などの線に選ぶ見た目の名前であり、層4は何の線かを知らない。点は物理画素で持つため、点あたり画素数で割って論理の点へ直し、欄の矩形の左上へ足す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の2・8。

use egui::{Color32, Painter, Pos2, Stroke};

use crate::{シーンビューへ重ねる線, 重ねる折れ線, 重ねる色};

/// 重ねる線の太さ(論理の点)。
const 線の太さ: f32 = 2.5;

impl 重ねる色 {
    fn to_egui色(self) -> Color32 {
        match self {
            Self::赤 => Color32::from_rgb(0xef, 0x44, 0x44),
            Self::緑 => Color32::from_rgb(0x22, 0xc5, 0x5e),
            Self::青 => Color32::from_rgb(0x3b, 0x82, 0xf6),
            Self::黄 => Color32::from_rgb(0xfa, 0xcc, 0x15),
            Self::白 => Color32::from_rgb(0xff, 0xff, 0xff),
            Self::橙 => Color32::from_rgb(0xf9, 0x73, 0x16),
        }
    }
}

impl 重ねる折れ線 {
    fn render折れ線(&self, ブラシ: &Painter, 矩形の左上: Pos2, 点あたり画素数: f32) {
        let 点の並び: Vec<Pos2> = self
            .点の並び()
            .iter()
            .map(|点| 矩形の左上 + egui::vec2(点.右へ().物理画素の数() / 点あたり画素数, 点.下へ().物理画素の数() / 点あたり画素数))
            .collect();
        ブラシ.add(egui::Shape::line(点の並び, Stroke::new(線の太さ, self.色().to_egui色())));
    }
}

impl シーンビューへ重ねる線 {
    /// 全部の折れ線を、矩形の左上を原点にしてブラシへ描く。ブラシは欄の矩形で切り抜いたものを渡す。
    pub(crate) fn render重ねる線(&self, ブラシ: &Painter, 矩形の左上: Pos2, 点あたり画素数: f32) {
        for 折れ線 in self.折れ線の並び() {
            折れ線.render折れ線(ブラシ, 矩形の左上, 点あたり画素数);
        }
    }
}
