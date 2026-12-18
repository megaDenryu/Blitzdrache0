//! @explain @purpose 成分の線形の値List: sRGB で符号化した画素の色の成分の8ビットの値ごとの、線形の値の列。ブラシが画素の元の色を線形へ直すときに参照する。
//! 列はブラシにもブラシの設定にも依らないので、プログラムの中で1回だけ作る(`符号化した成分の線形の値`)。

use std::sync::LazyLock;

use blitz_design::{MValueObject, M不変Data};

// @explain 成分の線形の値Listとは、sRGB で符号化した色の成分の8ビットの値(0〜255)ごとに、その値を線形へ直した値を、値の順に並べた256個の列のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 成分の線形の値List([f64; 256]);

impl M不変Data for 成分の線形の値List {}
impl MValueObject for 成分の線形の値List {}

// @explain @purpose sRGB で符号化した8ビットの色成分ごとの、対応する線形の値の列。ストロークごとに作り直さず、初めて参照したときに1回だけ作る。
pub(super) static 符号化した成分の線形の値: LazyLock<成分の線形の値List> = LazyLock::new(|| {
    let mut 線形の値list = [0.0; 256];
    for (値, 要素) in (0..=u8::MAX).zip(線形の値list.iter_mut()) {
        *要素 = calc符号化した成分の線形の値(f64::from(値) / 255.0);
    }
    成分の線形の値List(線形の値list)
});

impl 成分の線形の値List {
    // @explain 符号化した成分の8ビットの値に対応する線形の値を返す。
    pub(super) fn 線形の値(&self, 成分: u8) -> f64 {
        self.0[usize::from(成分)]
    }
}

// @external @explain sRGB で符号化した0〜1の成分を、線形の値へ変換する(sRGB の規格の式)。0未満の値は線形部分の式を使って負の値へ変換する。
pub(super) fn calc符号化した成分の線形の値(符号化した成分: f64) -> f64 {
    if 符号化した成分 <= 0.04045 {
        符号化した成分 / 12.92
    } else {
        ((符号化した成分 + 0.055) / 1.055).powf(2.4)
    }
}
