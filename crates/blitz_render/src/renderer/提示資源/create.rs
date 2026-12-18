//! @explain @purpose @contract @external 生成局面: 起動時に1度呼ぶ初回生成と、寸法変更を受けた次フレームに1度呼ぶ作り直し。
//! どちらもスワップチェーンを先に作り、それが実際に決めた画像数から提示同期を作る。
//! 2つの整合を決める箇所をこの1つの手順に閉じることで、初回と作り直しで違う画像数の組み合わせが生まれない。
//!
//! 作り直しはGPUの全作業の完了を待たない。古いスワップチェーンを新しいスワップチェーンの生成へ渡し(VulkanのoldSwapchain)、古い資源は退役させて呼び出し元へ返す。

use super::{提示資源, 退役した提示資源};
use crate::error::レンダラーError;
use crate::extent::{ウインドウ寸法, 非ゼロ寸法};
use crate::vulkan;
use crate::vulkan::gpuの装置::GPUの装置;
use crate::vulkan::surface::ウインドウに結び付く描画面;
use crate::提示の方式def::提示の方式;

impl 提示資源 {
    pub(in crate::renderer) fn try_new(装置: &GPUの装置, 描画面: &ウインドウに結び付く描画面, 要求寸法: ウインドウ寸法, 提示の方式: 提示の方式) -> Result<Self, レンダラーError> {
        let device = 装置.device();
        let swapchain = 装置.try_スワップチェーンを作る(描画面, 要求寸法, None, 提示の方式)?;
        let 提示同期 = match vulkan::sync::提示同期::try_new(device, swapchain.画像数()) {
            Ok(値) => 値,
            Err(エラー) => {
                swapchain.破棄する(device, 装置.swapchain_loader());
                return Err(エラー);
            }
        };
        Ok(Self { swapchain, 提示同期, 提示の方式 })
    }

    /// @explain @contract @external 今のスワップチェーンを古いスワップチェーンとして渡して(VulkanのoldSwapchain)、生成のときと同じ提示の方式で作り直し、古いスワップチェーンと提示同期を退役させて返す。
    /// GPUの全作業の完了を待たない。古い資源を使った送信と提示がGPUで終わるまで、呼び出し元が破棄待ちの列へ預ける。
    ///
    /// 注意: 作り直しが失敗したときは今の資源をそのまま残す。古いスワップチェーンは、新しいスワップチェーンの生成に渡した時点で退役し、画像を取得できなくなるため、呼び出し元はこのエラーをレンダラー全体の続行不能として扱う。
    pub(in crate::renderer) fn try_作り直して古い資源を退役させる(
        &mut self, 装置: &GPUの装置, 描画面: &ウインドウに結び付く描画面, 要求寸法: 非ゼロ寸法
    ) -> Result<退役した提示資源, レンダラーError> {
        let swapchain = 装置.try_スワップチェーンを作る(描画面, 要求寸法.ウインドウ寸法へ(), Some(&self.swapchain), self.提示の方式)?;
        let 提示同期 = match vulkan::sync::提示同期::try_new(装置.device(), swapchain.画像数()) {
            Ok(値) => 値,
            Err(エラー) => {
                swapchain.破棄する(装置.device(), 装置.swapchain_loader());
                return Err(エラー);
            }
        };
        let 古いスワップチェーン = std::mem::replace(&mut self.swapchain, swapchain);
        let 古い提示同期 = std::mem::replace(&mut self.提示同期, 提示同期);
        Ok(退役した提示資源::new(古いスワップチェーン, 古い提示同期))
    }
}
