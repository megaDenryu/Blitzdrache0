//! @explain @purpose @contract @see ライフサイクル局面: 起動時に1度の生成、寸法変更を受けた次フレームに1度の作り直し、終了時に1度の破棄。
//! 資源の作り直しと状態の`描画可能`への移行は必ず対で起きるため、両方をこの1箇所で行う。
//!
//! 作り直しはGPUの全作業の完了を待たず、古い資源を退役させて返す。破棄は、GPU上の全作業の完了待ちを呼び出し元が済ませてから呼ぶ。
//! 参照: crates/blitz_render/src/renderer/レンダラーdef.rs がレンダラー全体の破棄順を持つ。

use super::{提示, 要求寸法への追従の状況};
use crate::error::レンダラーError;
use crate::extent::{ウインドウ寸法, 非ゼロ寸法};
use crate::renderer::提示資源::{提示資源, 退役した提示資源};
use crate::vulkan::gpuの装置::GPUの装置;
use crate::vulkan::surface::ウインドウに結び付く描画面;
use crate::提示の方式def::提示の方式;

impl 提示 {
    /// @explain 要求寸法と提示の方式で資源を作る。作った直後の資源はその寸法に追従しているため、非ゼロ寸法なら描画可能から始まる。
    pub(in crate::renderer) fn try_new(装置: &GPUの装置, 描画面: &ウインドウに結び付く描画面, 要求寸法: ウインドウ寸法, 提示の方式: 提示の方式) -> Result<Self, レンダラーError> {
        Ok(Self {
            資源: 提示資源::try_new(装置, 描画面, 要求寸法, 提示の方式)?,
            追従の状況: 要求寸法への追従の状況::生成直後(要求寸法),
        })
    }

    /// @explain @contract 陳腐化した資源を要求寸法で作り直して描画可能へ移し、退役させた古い資源を返す。GPUの全作業の完了は待たない。
    ///
    /// 前提: 呼び出し元は`陳腐化`から取り出した寸法を渡す。そのため作り直した資源の寸法と状態の要求寸法は一致する。
    /// 注意: 作り直しが失敗したときは状態を動かさない。資源は使用不能なまま陳腐化として残り、呼び出し元がエラーを上位へ伝える。
    pub(in crate::renderer) fn try_作り直す(&mut self, 装置: &GPUの装置, 描画面: &ウインドウに結び付く描画面, 要求寸法: 非ゼロ寸法) -> Result<退役した提示資源, レンダラーError> {
        let 退役 = self.資源.try_作り直して古い資源を退役させる(装置, 描画面, 要求寸法)?;
        self.追従の状況 = self.追従の状況.再構築を終えた();
        Ok(退役)
    }

    pub(in crate::renderer) fn 提示の方式(&self) -> 提示の方式 {
        self.資源.提示の方式()
    }

    pub(in crate::renderer) fn 破棄する(&self, device: &ash::Device, swapchain_loader: &ash::khr::swapchain::Device) {
        self.資源.破棄する(device, swapchain_loader);
    }
}
