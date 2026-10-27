//! QRの升目: 文から作った QR コードの、暗い升目と明るい升目の並びと、それを egui の欄へ黒い四角で描くための矩形の並び。画像の資源を持たず、qrcode クレートは升目を作る1か所(ここ)だけが使う。
//! 白い縁(規格が求める4升目)は升目の外側へ足して描く。スマホのカメラが読むには、暗い升目と同じ色の下地の外に明るい縁が要るためである。
//! 暗い升目は、同じ行の連なりを1つの矩形にまとめる。矩形の数を減らし、隣り合う升目のつなぎ目に隙間が出ないよう、少し重ねる。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」。

#[cfg(test)]
#[path = "qrの升目def/qrの升目足場tests.rs"]
mod qrの升目足場tests;

use blitz_design::{MValueObject, M不変Data};
use qrcode::types::{Color, QrError};
use qrcode::{EcLevel, QrCode};
use sengen_egui::{図の点, 図の矩形};
use thiserror::Error;

/// 暗い升目の外側に足す明るい縁の升目の数。QR コードの規格が求める4升目である。
const 白い縁の升目の数: u32 = 4;
/// 隣り合う矩形のつなぎ目に隙間が出ないよう、各矩形の四辺へ足す画素の数。
const つなぎ目を隠す重ね代: f64 = 0.3;

/// QRの升目の生成Errorとは、文から QR コードを作れなかった理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum QRの升目の生成Error {
    /// 文が長すぎるなど、QR コードの規格に収まらない。
    #[error("QR コードにできない文: {0}")]
    符号にできない(QrError),
    /// 一辺の升目の数を数の型へ直せない。
    #[error("QR コードの一辺の升目の数 {0} を数の型へ直せない")]
    一辺を数にできない(usize),
}

/// QRの升目とは、QR コードの一辺の升目の数と、行ごとの暗い升目の並びのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QRの升目 {
    一辺: u32,
    行の並び: Vec<Vec<bool>>, // 暗い升目が true。行は上から、升目は左から
}

impl M不変Data for QRの升目 {}
impl MValueObject for QRの升目 {}

impl QRの升目 {
    /// 文から QR コードの升目を作る。誤り訂正の水準は中(M)であり、版は文の長さから qrcode が選ぶ。
    pub fn try_from文(文: &str) -> Result<Self, QRの升目の生成Error> {
        let 符号 = QrCode::with_error_correction_level(文, EcLevel::M).map_err(QRの升目の生成Error::符号にできない)?;
        let 幅 = 符号.width();
        let 一辺 = u32::try_from(幅).map_err(|_| QRの升目の生成Error::一辺を数にできない(幅))?;
        let 色の並び = 符号.to_colors();
        let 行の並び = 色の並び.chunks(幅).map(|行| 行.iter().map(|色| *色 == Color::Dark).collect()).collect();
        Ok(Self { 一辺, 行の並び })
    }

    /// 白い縁を含めない、一辺の升目の数。版 v の QR コードは 17 + 4v である。
    pub fn 一辺の升目の数(&self) -> u32 {
        self.一辺
    }

    /// 白い縁を含めた、一辺の升目の数。
    pub fn 縁を含めた一辺の升目の数(&self) -> u32 {
        self.一辺の升目の数() + 白い縁の升目の数 * 2
    }

    /// 一升目を `一升目の画素` 画素で描くときの、白い縁を含めた全体の矩形。左上が原点である。
    pub fn 全体の矩形(&self, 一升目の画素: f64) -> 図の矩形 {
        let 一辺 = f64::from(self.縁を含めた一辺の升目の数()) * 一升目の画素;
        図の矩形::二つの角から作る(図の点::生成する(0.0, 0.0), 図の点::生成する(一辺, 一辺))
    }

    /// 一升目を `一升目の画素` 画素で描くときの、暗い升目の矩形の並び。白い縁の分だけ内側へ寄せ、同じ行の連なりを1つにまとめる。
    pub fn 暗い連なりの矩形の並び(&self, 一升目の画素: f64) -> Vec<図の矩形> {
        let 縁 = f64::from(白い縁の升目の数);
        let mut 矩形の並び = Vec::new();
        let mut 縦 = 縁;
        for 行 in &self.行の並び {
            let mut 横 = 縁;
            let mut 連なりの始め: Option<f64> = None;
            for 暗いか in 行 {
                match (*暗いか, 連なりの始め) {
                    (true, None) => 連なりの始め = Some(横),
                    (false, Some(始め)) => {
                        矩形の並び.push(連なりの矩形(始め, 横, 縦, 一升目の画素));
                        連なりの始め = None;
                    }
                    (true, Some(_)) | (false, None) => {}
                }
                横 += 1.0;
            }
            if let Some(始め) = 連なりの始め {
                矩形の並び.push(連なりの矩形(始め, 横, 縦, 一升目の画素));
            }
            縦 += 1.0;
        }
        矩形の並び
    }
}

// 升目の単位の始めと終わりの横の位置と行の縦の位置から、画素の単位の矩形を作る。
fn 連なりの矩形(始め: f64, 終わり: f64, 縦: f64, 一升目の画素: f64) -> 図の矩形 {
    図の矩形::二つの角から作る(
        図の点::生成する(始め * 一升目の画素 - つなぎ目を隠す重ね代, 縦 * 一升目の画素 - つなぎ目を隠す重ね代),
        図の点::生成する(終わり * 一升目の画素 + つなぎ目を隠す重ね代, (縦 + 1.0) * 一升目の画素 + つなぎ目を隠す重ね代),
    )
}
