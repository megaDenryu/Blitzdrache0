//! @purpose @explain 描いた後の観測: 描画を1回終えた後にレンダラーとエディターから読む値の組。計測の局面が次の局面を決める入力であり、レンダラーを借りている間でなく、借用の外で局面を決めるために値として持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_render::{ウインドウ寸法, 暖機の状態};

use super::シーンビューの描き直しdef::シーンビューの描き直し;
use super::標本の読み出しdef::標本の読み出し;
use super::計測の終わり方def::計測Error;
use super::計画def::シーンビュー4つのGPU時間の計測の計画;

/// @explain 描いた後の観測とは、描画を1回終えた後の、暖機の状態と標本の読み出しと、メインのウインドウの今の物理寸法と、シーンビューの描き直しの組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 描いた後の観測 {
    暖機: 暖機の状態,
    標本: 標本の読み出し,
    寸法: ウインドウ寸法,
    描き直し: シーンビューの描き直し,
}

impl M不変Data for 描いた後の観測 {}
impl MValueObject for 描いた後の観測 {}

impl 描いた後の観測 {
    pub(super) fn from暖機と標本と寸法と描き直し(暖機: 暖機の状態, 標本: 標本の読み出し, 寸法: ウインドウ寸法, 描き直し: シーンビューの描き直し) -> Self {
        Self { 暖機, 標本, 寸法, 描き直し }
    }

    pub(super) fn 暖機(&self) -> 暖機の状態 {
        self.暖機
    }

    pub(super) fn 標本(&self) -> &標本の読み出し {
        &self.標本
    }

    pub(super) fn 描き直し(&self) -> シーンビューの描き直し {
        self.描き直し
    }

    // @explain メインのウインドウの内側が計画の寸法でなければ、実際の寸法を理由にして失敗を返す。
    pub(super) fn check寸法(&self, 計画: &シーンビュー4つのGPU時間の計測の計画) -> Result<(), 計測Error> {
        if self.寸法 == 計画.ウインドウの寸法() {
            Ok(())
        } else {
            Err(計測Error::ウインドウの寸法が違う {
                要る寸法: 計画.ウインドウの寸法(),
                実際: self.寸法,
            })
        }
    }
}
