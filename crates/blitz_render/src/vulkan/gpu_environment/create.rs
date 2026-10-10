//! 生成局面: 起動時に1度だけ組み立てるGPU環境自身と、その保持ハンドルを材料にして作る資源
//! (実表示計測・スワップチェーン)の生成。実表示計測の対応判定は論理デバイス生成より前に行う。
//! 有効化していない拡張の機能構造体を連結するとデバイス生成が失敗するため、判定と有効化を離せない。

use std::sync::Arc;

use ash::vk;

use super::GPU環境;
use super::組み立て途中のgpu環境の定義::組み立て途中のGPU環境;
use crate::descriptor_indexing_limits::ディスクリプタ索引上限;
use crate::error::レンダラーError;
use crate::extent::ウィンドウ寸法;
use crate::present_display::{実表示計測状況, 実表示計測要求};
use crate::renderer::ウィンドウのハンドルの元;
use crate::validation_counter::検証カウンタ;
use crate::vulkan;
use crate::vulkan::present_timing::実表示計測;
use crate::vulkan::surface::ウィンドウに結び付く描画面;
use crate::vulkan::swapchain::スワップチェーン;
use crate::vulkan::tracked_device::GPUデバイス;
use crate::提示の方式の定義::提示の方式;

impl GPU環境 {
    /// ハンドルの元はこの環境が描画面の中に持ち、描画面を破棄するまで手放さない。instanceを作った後で生成が失敗したときは、`組み立て途中のGPU環境`が作った子とinstanceを破棄してから、ハンドルの元を手放す。
    pub(crate) fn try_new(ハンドルの元: Arc<dyn ウィンドウのハンドルの元>, 検証カウンタ: &検証カウンタ, 実表示計測要求: 実表示計測要求) -> Result<Self, レンダラーError> {
        let デバッグ有効か = cfg!(debug_assertions);
        // 安全性: プロセス内で他にVulkanローダーを読み込んでいないことは
        // blitz_appがコンポジションルートとして唯一のレンダラーのみ生成することで保証する。
        let entry = unsafe { ash::Entry::load()? };

        let 表示ハンドル = ハンドルの元.display_handle()?.as_raw();
        let instance = vulkan::instance::try_生成する(&entry, 表示ハンドル, デバッグ有効か)?;
        組み立て途中のGPU環境::new(entry, instance).try_環境を完成させる(デバッグ有効か, 表示ハンドル, ハンドルの元, 検証カウンタ, 実表示計測要求)
    }

    /// 論理デバイスで実際に有効化した拡張と一致する実表示計測を作る。
    pub(crate) fn to実表示計測(&self) -> 実表示計測 {
        実表示計測::new(&self.instance, &self.device, self.実表示計測状況)
    }

    /// 物理デバイス・サーフェス・両ローダーをスワップチェーン生成へ貸す。呼び出し側は寸法と旧スワップチェーンと提示の方式だけを決める。
    /// 旧スワップチェーンを渡すとVulkanのoldSwapchain経路で作り直す。破棄を先に済ませる呼び出し元は`None`を渡す。
    pub(crate) fn try_スワップチェーンを作る(
        &self, 要求寸法: ウィンドウ寸法, 旧スワップチェーン: Option<&スワップチェーン>, 提示の方式: 提示の方式
    ) -> Result<スワップチェーン, レンダラーError> {
        スワップチェーン::try_new(
            self.physical_device,
            &self.device,
            self.描画面.読み込み係(),
            self.描画面.サーフェス(),
            &self.swapchain_loader,
            要求寸法,
            旧スワップチェーン.map_or(vk::SwapchainKHR::null(), |前の| 前の.handle),
            提示の方式,
        )
    }
}

// 描画面へ提示できる物理デバイスを選び、その上に論理デバイスを作った結果。論理デバイスの生成はこの手順の最後の段であり、この手順が失敗したときに論理デバイスは残っていない。そのため失敗したときに片付けるものは、組み立て途中のGPU環境が持つ描画面・メッセンジャー・instanceの3つに限る。
pub(super) struct 選んだ物理デバイスと作った論理デバイス {
    pub(super) physical_device: vk::PhysicalDevice,
    pub(super) キューファミリ添字: u32,
    pub(super) ディスクリプタ索引上限: ディスクリプタ索引上限,
    pub(super) device: GPUデバイス,
    pub(super) queue: vk::Queue,
    pub(super) 実表示計測状況: 実表示計測状況,
}

impl 選んだ物理デバイスと作った論理デバイス {
    pub(super) fn try_選んで作る(instance: &ash::Instance, 描画面: &ウィンドウに結び付く描画面, 実表示計測要求: 実表示計測要求) -> Result<Self, レンダラーError> {
        let (physical_device, キューファミリ添字) = vulkan::physical_device::try_物理デバイスとキューファミリを選定する(instance, 描画面.読み込み係(), 描画面.サーフェス())?;
        // 索引の機能は選定が候補を絞る条件として見ており、ここへ来た時点で選ばれた1台は満たしている。
        // ここで読むのは、その1台の表容量に効く上限だけである。
        let ディスクリプタ索引上限 = vulkan::descriptor_indexing::上限を採取する(instance, physical_device);
        let 大点描画対応 = vulkan::physical_device::大きな点描画に対応するか(instance, physical_device);
        let 実表示計測状況 = vulkan::present_timing::調べる(instance, physical_device, 実表示計測要求);
        let (device, queue) = vulkan::device::try_生成する(instance, physical_device, キューファミリ添字, 大点描画対応, 実表示計測状況)?;
        Ok(Self {
            physical_device,
            キューファミリ添字,
            ディスクリプタ索引上限,
            device,
            queue,
            実表示計測状況,
        })
    }
}
