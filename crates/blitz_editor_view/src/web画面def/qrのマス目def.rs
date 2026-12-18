//! @external @explain @purpose @see QRのマス目: 文から作った QR コードの、暗いマス目と明るいマス目の並びと、それを egui の欄へ黒い四角で描くための矩形の並び。画像の資源を持たず、qrcode クレートはマス目を作る1か所(ここ)だけが使う。
//! 白い縁(規格が求める4マス目)はマス目の外側へ足して描く。スマホのカメラが読むには、暗いマス目と同じ色の下地の外に明るい縁が要るためである。
//! 暗いマス目は、同じ行の連なりを1つの矩形にまとめる。矩形の数を減らし、隣り合うマス目のつなぎ目に隙間が出ないよう、少し重ねる。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」。

use crate::{画面に出す理由, 画面の案内};
use blitz_design::{MValueObject, M不変Data};
use qrcode::types::{Color, QrError};
use qrcode::{EcLevel, QrCode};
use sengen_egui::{図の点, 図の矩形};
use thiserror::Error;

/// @external @explain 暗いマス目の外側に足す明るい縁のマス目の数。QR コードの規格が求める4マス目である。
const 白い縁のマス目の数: u32 = 4;
/// @purpose @explain 隣り合う矩形のつなぎ目に隙間が出ないよう、各矩形の四辺へ足す画素の数。
const つなぎ目を隠す重ね代: f64 = 0.3;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum QRのマス目の生成Error {
    /// @external @explain 文が長すぎるなど、QR コードの規格に収まらない。
    #[error("QR コードにできない文: {0}")]
    符号にできない(QrError),
    #[error("QR コードの一辺の升目の数 {0} を数の型へ直せない")]
    一辺を数にできない(usize),
}

/// @explain QRのマス目とは、QR コードの一辺のマス目の数と、行ごとの暗いマス目の並びのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QRのマス目 {
    一辺: u32,
    行の並び: Vec<Vec<bool>>, // 暗いマス目が true。行は上から、マス目は左から
}

impl M不変Data for QRのマス目 {}
impl MValueObject for QRのマス目 {}

impl QRのマス目 {
    /// @external @explain 文から QR コードのマス目を作る。誤り訂正の水準は中(M)であり、版は文の長さから qrcode が選ぶ。
    pub fn try_from文(文: &str) -> Result<Self, QRのマス目の生成Error> {
        let 符号 = QrCode::with_error_correction_level(文, EcLevel::M).map_err(QRのマス目の生成Error::符号にできない)?;
        let 幅 = 符号.width();
        let 一辺 = u32::try_from(幅).map_err(|_| QRのマス目の生成Error::一辺を数にできない(幅))?;
        let 色の並び = 符号.to_colors();
        let 行の並び = 色の並び.chunks(幅).map(|行| 行.iter().map(|色| *色 == Color::Dark).collect()).collect();
        Ok(Self { 一辺, 行の並び })
    }

    /// @external @explain 白い縁を含めない、一辺のマス目の数。版 v の QR コードは 17 + 4v である。
    pub fn 一辺のマス目の数(&self) -> u32 {
        self.一辺
    }

    pub fn 縁を含めた一辺のマス目の数(&self) -> u32 {
        self.一辺のマス目の数() + 白い縁のマス目の数 * 2
    }

    /// @explain @purpose @contract 使える幅に白い縁を含めた全体が収まる、整数の一マスの画素数。`上限` を超えず、1を下回らない。整数にするのは、マス目の境目がにじまないようにするためである。
    pub fn 幅に収まる1マスの画素数(&self, 使える幅: f64, 上限: f64) -> f64 {
        (使える幅 / f64::from(self.縁を含めた一辺のマス目の数())).floor().clamp(1.0, 上限)
    }

    /// @explain 1マスを `一マスの画素数` 画素で描くときの、白い縁を含めた全体の矩形。左上が原点である。
    pub fn 全体の矩形(&self, 一マスの画素数: f64) -> 図の矩形 {
        let 一辺 = f64::from(self.縁を含めた一辺のマス目の数()) * 一マスの画素数;
        図の矩形::二つの角から作る(図の点::生成する(0.0, 0.0), 図の点::生成する(一辺, 一辺))
    }

    /// @explain 1マスを `一マスの画素数` 画素で描くときの、暗いマス目の矩形の並び。白い縁の分だけ内側へ寄せ、同じ行の連なりを1つにまとめる。
    pub fn 暗い連なりの矩形の並び(&self, 一マスの画素数: f64) -> Vec<図の矩形> {
        let 縁 = f64::from(白い縁のマス目の数);
        let mut 矩形の並び = Vec::new();
        let mut 縦 = 縁;
        for 行 in &self.行の並び {
            let mut 横 = 縁;
            let mut 連なりの始め: Option<f64> = None;
            for 暗いか in 行 {
                match (*暗いか, 連なりの始め) {
                    (true, None) => 連なりの始め = Some(横),
                    (false, Some(始め)) => {
                        矩形の並び.push(連なりの矩形(始め, 横, 縦, 一マスの画素数));
                        連なりの始め = None;
                    }
                    (true, Some(_)) | (false, None) => {}
                }
                横 += 1.0;
            }
            if let Some(始め) = 連なりの始め {
                矩形の並び.push(連なりの矩形(始め, 横, 縦, 一マスの画素数));
            }
            縦 += 1.0;
        }
        矩形の並び
    }
}

// @explain マス目の単位の始めと終わりの横の位置と行の縦の位置から、画素の単位の矩形を作る。
fn 連なりの矩形(始め: f64, 終わり: f64, 縦: f64, 一マスの画素数: f64) -> 図の矩形 {
    図の矩形::二つの角から作る(
        図の点::生成する(始め * 一マスの画素数 - つなぎ目を隠す重ね代, 縦 * 一マスの画素数 - つなぎ目を隠す重ね代),
        図の点::生成する(終わり * 一マスの画素数 + つなぎ目を隠す重ね代, (縦 + 1.0) * 一マスの画素数 + つなぎ目を隠す重ね代),
    )
}

impl 画面に出す理由 for QRのマス目の生成Error {
    fn 画面への案内(&self) -> 画面の案内 {
        let 理由 = match self {
            Self::符号にできない(_) => "配信の URL を QR コードに変換できません。",
            Self::一辺を数にできない(_) => "QR コードが大きすぎて表示できません。",
        };
        画面の案内::from定数(理由, "配信の URL をブラウザに入力するか、「ブラウザで開く」を押してください。")
    }
}
