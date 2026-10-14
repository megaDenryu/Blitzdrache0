//! 描いた後の観測: 描画を1回終えた後にレンダラーから読む値の組。計測の局面が次の局面を決める入力であり、レンダラーを借りずに試験できるようにするために値として持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_render::{ウィンドウ寸法, フレームのGPU時間の読み出し, 暖機の状態};

use super::計測の終わり方def::計測の失敗;
use super::計画def::シーンビュー4つのGPU時間の計測の計画;

/// 描いた後の観測とは、描画を1回終えた後にレンダラーから読む、暖機の状態とフレームのGPU時間の読み出しと、メインのウインドウの今の物理寸法の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 描いた後の観測<'a> {
    暖機: 暖機の状態,
    読み出し: フレームのGPU時間の読み出し<'a>,
    寸法: ウィンドウ寸法,
}

impl M不変Data for 描いた後の観測<'_> {}
impl MValueObject for 描いた後の観測<'_> {}

impl<'a> 描いた後の観測<'a> {
    pub(super) fn new(暖機: 暖機の状態, 読み出し: フレームのGPU時間の読み出し<'a>, 寸法: ウィンドウ寸法) -> Self {
        Self { 暖機, 読み出し, 寸法 }
    }

    pub(super) fn 暖機(&self) -> 暖機の状態 {
        self.暖機
    }

    pub(super) fn 読み出し(&self) -> フレームのGPU時間の読み出し<'a> {
        self.読み出し
    }

    // メインのウインドウの内側が計画の寸法でなければ、実際の寸法を理由にして失敗を返す。
    pub(super) fn check寸法(&self, 計画: &シーンビュー4つのGPU時間の計測の計画) -> Result<(), 計測の失敗> {
        if self.寸法 == 計画.ウインドウの寸法() {
            Ok(())
        } else {
            Err(計測の失敗::ウインドウの寸法が違う {
                要る寸法: 計画.ウインドウの寸法(),
                実際: self.寸法,
            })
        }
    }
}
