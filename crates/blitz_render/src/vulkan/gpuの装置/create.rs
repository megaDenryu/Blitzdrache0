//! @explain @contract GPUの装置の生成と、装置が保持するハンドルを材料にして作る資源(実表示計測・スワップチェーン)の生成。実表示計測の対応判定は論理デバイス生成より前に行う。
//! 有効化していない拡張の機能構造体を連結するとデバイス生成が失敗するため、判定と有効化を離せない。

use std::sync::Arc;

use ash::vk;

use super::GPUの装置;
use super::物理デバイス問い合わせdef::物理デバイス問い合わせ;
use super::組み立て途中のgpuの装置def::組み立て途中のGPUの装置;
use crate::error::レンダラーError;
use crate::extent::ウインドウ寸法;
use crate::gpuの名前def::GPUの名前;
use crate::renderer::ウインドウのハンドルの元;
use crate::vulkan;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::surface::ウインドウに結び付く描画面;
use crate::vulkan::swapchain::スワップチェーン;
use crate::vulkan::実表示計測::実表示計測;
use crate::ディスクリプタ索引上限def::ディスクリプタ索引上限;
use crate::実表示時刻計測::{実表示計測状況, 実表示計測要求};
use crate::提示の方式def::提示の方式;
use crate::検証カウンタdef::検証カウンタ;

/// @explain @purpose 装置の生成が返す、装置と、物理デバイスの選定に貸したメインのウインドウの描画面の組。描画面の持ち主は装置でなくウインドウの描画先であるため、呼び出し側が受け取ってウインドウの描画先へ渡す。
pub(crate) struct GPUの装置とメインの描画面 {
    pub(crate) 装置: GPUの装置,
    pub(crate) メインの描画面: ウインドウに結び付く描画面,
}

impl GPUの装置 {
    /// @explain @contract メインのウインドウの描画面を作り、それへ提示できる物理デバイスを選んで装置を作る。ハンドルの元は返す描画面の中に入り、描画面を破棄するまで手放されない。
    /// instanceを作った後で生成が失敗したときは、`組み立て途中のGPUの装置`が作った子とinstanceを破棄してから、ハンドルの元を手放す。
    pub(crate) fn try_new(
        メインのウインドウのハンドルの元: Arc<dyn ウインドウのハンドルの元>, 検証カウンタ: &検証カウンタ, 実表示計測要求: 実表示計測要求
    ) -> Result<GPUの装置とメインの描画面, レンダラーError> {
        let デバッグ有効か = cfg!(debug_assertions);
        // @safety 安全性: プロセス内で他にVulkanローダーを読み込んでいないことは
        // blitz_appがコンポジションルートとして唯一のレンダラーのみ生成することで保証する。
        let entry = unsafe { ash::Entry::load()? };

        let 表示ハンドル = メインのウインドウのハンドルの元.display_handle()?.as_raw();
        let instance = vulkan::instance::try_生成する(&entry, 表示ハンドル, デバッグ有効か)?;
        組み立て途中のGPUの装置::new(entry, instance).try_装置を完成させる(デバッグ有効か, 表示ハンドル, メインのウインドウのハンドルの元, 検証カウンタ, 実表示計測要求)
    }

    /// @contract @explain 論理デバイスで実際に有効化した拡張と一致する実表示計測を作る。
    pub(crate) fn to実表示計測(&self) -> 実表示計測 {
        実表示計測::new(&self.instance, &self.device, self.実表示計測状況)
    }

    /// @explain @contract 物理デバイスと両ローダーと、呼び出し側が渡す描画面のサーフェスをスワップチェーン生成へ貸す。呼び出し側は描画面と寸法と旧スワップチェーンと提示の方式だけを決める。
    /// 旧スワップチェーンを渡すとVulkanのoldSwapchain経路で作り直す。破棄を先に済ませる呼び出し元は`None`を渡す。
    pub(crate) fn try_スワップチェーンを作る(
        &self,
        描画面: &ウインドウに結び付く描画面,
        要求寸法: ウインドウ寸法,
        旧スワップチェーン: Option<&スワップチェーン>,
        提示の方式: 提示の方式,
    ) -> Result<スワップチェーン, レンダラーError> {
        スワップチェーン::try_new(
            self.physical_device,
            &self.device,
            描画面.読み込み係(),
            描画面.サーフェス(),
            &self.swapchain_loader,
            要求寸法,
            旧スワップチェーン.map_or(vk::SwapchainKHR::null(), |前の| 前の.handle),
            提示の方式,
        )
    }
}

// @explain @contract 描画面へ提示できる物理デバイスを選び、その上に論理デバイスを作った結果。論理デバイスの生成はこの手順の最後の段であり、この手順が失敗したときに論理デバイスは残っていない。そのため失敗したときに片付けるものは、組み立て途中のGPUの装置が持つ描画面・メッセンジャー・instanceの3つに限る。
pub(super) struct 選んだ物理デバイスと作った論理デバイス {
    pub(super) physical_device: vk::PhysicalDevice,
    pub(super) キューファミリ添字: u32,
    pub(super) ディスクリプタ索引上限: ディスクリプタ索引上限,
    pub(super) device: GPUデバイス,
    pub(super) queue: vk::Queue,
    pub(super) 実表示計測状況: 実表示計測状況,
    pub(super) gpuの名前: GPUの名前,                                 // 選んだ物理デバイスのドライバが報告する名前
    pub(super) メモリプロパティ: vk::PhysicalDeviceMemoryProperties, // 選んだ物理デバイスのメモリの性質。装置の寿命のあいだ変わらないので、ここで1回だけ読む
}

impl 選んだ物理デバイスと作った論理デバイス {
    pub(super) fn try_選んで作る(instance: &ash::Instance, 描画面: &ウインドウに結び付く描画面, 実表示計測要求: 実表示計測要求) -> Result<Self, レンダラーError> {
        let (physical_device, キューファミリ添字) = vulkan::物理デバイスの選定::try_物理デバイスとキューファミリを選定する(instance, 描画面.読み込み係(), 描画面.サーフェス())?;
        // @explain @contract 索引の機能は選定が候補を絞る条件として見ており、ここへ来た時点で選ばれた1台は満たしている。
        // ここで読むのは、その1台の表容量に効く上限だけである。
        let ディスクリプタ索引上限 = vulkan::ディスクリプタ索引機能::上限を採取する(instance, physical_device);
        let 大点描画対応 = vulkan::物理デバイスの選定::大きな点描画に対応するか(instance, physical_device);
        let 実表示計測状況 = vulkan::実表示計測::調べる(instance, physical_device, 実表示計測要求);
        let 問い合わせ = 物理デバイス問い合わせ::new(instance, physical_device);
        let gpuの名前 = 問い合わせ.gpuの名前を読み出す();
        let メモリプロパティ = 問い合わせ.メモリプロパティを取得する();
        let (device, queue) = vulkan::device::try_生成する(instance, physical_device, キューファミリ添字, 大点描画対応, 実表示計測状況)?;
        Ok(Self {
            physical_device,
            キューファミリ添字,
            ディスクリプタ索引上限,
            device,
            queue,
            実表示計測状況,
            gpuの名前,
            メモリプロパティ,
        })
    }
}
