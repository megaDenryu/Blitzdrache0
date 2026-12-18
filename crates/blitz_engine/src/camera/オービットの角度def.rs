//! @explain @contract オービットカメラのヨーとピッチとピッチの範囲。ピッチが常に生成時に受け取った範囲へ収まる不変条件をここが守る。
//! 注視点・距離はここに無い。角度は操作意図と姿勢の書き換えでだけ変わる。

use blitz_math::ラジアン;

use super::intent::カメラの操作意図;
use super::ピッチの範囲def::ピッチの範囲;

pub(super) struct オービットの角度 {
    ヨー: ラジアン,
    ピッチ: ラジアン,
    ピッチ範囲: ピッチの範囲,
}

impl オービットの角度 {
    /// @explain ヨー0・ピッチ0から始める。ピッチ0は受け取った範囲へ収める。
    pub(super) fn new(ピッチ範囲: ピッチの範囲) -> Self {
        Self {
            ヨー: ラジアン::new(0.0),
            ピッチ: ピッチ範囲.収める(ラジアン::new(0.0)),
            ピッチ範囲,
        }
    }

    pub(super) fn ヨー(&self) -> ラジアン {
        self.ヨー
    }

    pub(super) fn ピッチ(&self) -> ラジアン {
        self.ピッチ
    }

    pub(super) fn ピッチの範囲(&self) -> ピッチの範囲 {
        self.ピッチ範囲
    }

    /// @explain 操作意図のヨー差分とピッチ差分を足す。ピッチは範囲へ収める。
    pub(super) fn apply操作意図(&mut self, 意図: カメラの操作意図) {
        self.ヨー = self.ヨー + 意図.ヨー差分();
        self.ピッチ = self.ピッチ範囲.収める(self.ピッチ + 意図.ピッチ差分());
    }

    /// @explain ヨーとピッチを絶対値で書き換える。ピッチは範囲へ収める。
    pub(super) fn set角度(&mut self, ヨー: ラジアン, ピッチ: ラジアン) {
        self.ヨー = ヨー;
        self.ピッチ = self.ピッチ範囲.収める(ピッチ);
    }
}
