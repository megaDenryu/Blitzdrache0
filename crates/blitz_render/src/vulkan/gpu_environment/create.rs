//! 生成局面: 起動時に1度だけ組み立てるGPU環境自身と、その保持ハンドルを材料にして作る資源
//! (実表示計測・スワップチェーン)の生成。実表示計測の対応判定は論理デバイス生成より前に行う。
//! 有効化していない拡張の機能構造体を連結するとデバイス生成が失敗するため、判定と有効化を離せない。

use std::sync::Arc;

use ash::vk;
use raw_window_handle::HasDisplayHandle;

use super::GPU環境;
use crate::descriptor_indexing_limits::ディスクリプタ索引上限;
use crate::error::{レンダラーエラー, 生成要求不一致エラー};
use crate::extent::ウィンドウ寸法;
use crate::present_display::{実表示計測状況, 実表示計測要求};
use crate::renderer::ウインドウのハンドルの元;
use crate::validation_counter::検証カウンタ;
use crate::vulkan;
use crate::vulkan::present_timing::実表示計測;
use crate::vulkan::surface::ウインドウに結び付く描画面;
use crate::vulkan::swapchain::スワップチェーン;
use crate::vulkan::tracked_device::GPUデバイス;

impl GPU環境 {
    /// ハンドルの元はこの環境が描画面の中に持ち、描画面を破棄するまで手放さない。描画面を作った後で生成が失敗したときは、描画面とメッセンジャーとinstanceを破棄してから、ハンドルの元を手放す。
    pub(crate) fn 生成する(ハンドルの元: Arc<dyn ウインドウのハンドルの元>, 検証カウンタ: &検証カウンタ, 実表示計測要求: 実表示計測要求) -> Result<Self, レンダラーエラー> {
        let デバッグ有効か = cfg!(debug_assertions);
        // 安全性: プロセス内で他にVulkanローダーを読み込んでいないことは
        // blitz_appがコンポジションルートとして唯一のレンダラーのみ生成することで保証する。
        let entry = unsafe { ash::Entry::load()? };

        let 表示ハンドル = ハンドルの元.display_handle().map_err(生成要求不一致エラー::ハンドルの取り出しの失敗から作る)?.as_raw();
        let instance = vulkan::instance::生成する(&entry, 表示ハンドル, デバッグ有効か)?;
        let デバッグメッセンジャー = デバッグ有効か.then(|| vulkan::debug_messenger::デバッグメッセンジャー::生成する(&entry, &instance, 検証カウンタ)).transpose()?;

        let 描画面 = ウインドウに結び付く描画面::生成する(&entry, &instance, ハンドルの元)?;
        let デバイス = match 選んだ物理デバイスと作った論理デバイス::選んで作る(&instance, &描画面, 実表示計測要求) {
            Ok(値) => 値,
            Err(誤り) => {
                描画面.破棄する();
                if let Some(メッセンジャー) = &デバッグメッセンジャー {
                    メッセンジャー.破棄する();
                }
                // 安全性: instanceはこの関数だけが持ち、論理デバイスは作られておらず、子のサーフェスとメッセンジャーは直前に破棄した。
                unsafe { instance.destroy_instance(None) };
                return Err(誤り);
            }
        };
        let swapchain_loader = ash::khr::swapchain::Device::new(&instance, &デバイス.device);

        Ok(Self {
            entry,
            instance,
            デバッグメッセンジャー,
            描画面,
            physical_device: デバイス.physical_device,
            device: デバイス.device,
            queue: デバイス.queue,
            キューファミリ添字: デバイス.キューファミリ添字,
            swapchain_loader,
            実表示計測状況: デバイス.実表示計測状況,
            ディスクリプタ索引上限: デバイス.ディスクリプタ索引上限,
        })
    }

    /// 論理デバイスで実際に有効化した拡張と一致する実表示計測を作る。
    pub(crate) fn 実表示計測を作る(&self) -> 実表示計測 {
        実表示計測::生成する(&self.instance, &self.device, self.実表示計測状況)
    }

    /// 物理デバイス・サーフェス・両ローダーをスワップチェーン生成へ貸す。呼び出し側は寸法と旧スワップチェーンだけを決める。
    /// 旧スワップチェーンを渡すとVulkanのoldSwapchain経路で作り直す。破棄を先に済ませる呼び出し元は`None`を渡す。
    pub(crate) fn スワップチェーンを作る(&self, 要求寸法: ウィンドウ寸法, 旧スワップチェーン: Option<&スワップチェーン>) -> Result<スワップチェーン, レンダラーエラー> {
        スワップチェーン::生成する(
            self.physical_device,
            &self.device,
            self.描画面.読み込み係(),
            self.描画面.サーフェス(),
            &self.swapchain_loader,
            要求寸法,
            旧スワップチェーン.map_or(vk::SwapchainKHR::null(), |前の| 前の.handle),
        )
    }
}

// 描画面へ提示できる物理デバイスを選び、その上に論理デバイスを作った結果。論理デバイスを作るまでの手順を1つの失敗の経路にまとめ、失敗したときに片付けるものを描画面・メッセンジャー・instanceの3つに限る。
struct 選んだ物理デバイスと作った論理デバイス {
    physical_device: vk::PhysicalDevice,
    キューファミリ添字: u32,
    ディスクリプタ索引上限: ディスクリプタ索引上限,
    device: GPUデバイス,
    queue: vk::Queue,
    実表示計測状況: 実表示計測状況,
}

impl 選んだ物理デバイスと作った論理デバイス {
    fn 選んで作る(instance: &ash::Instance, 描画面: &ウインドウに結び付く描画面, 実表示計測要求: 実表示計測要求) -> Result<Self, レンダラーエラー> {
        let (physical_device, キューファミリ添字) = vulkan::physical_device::物理デバイスとキューファミリを選定する(instance, 描画面.読み込み係(), 描画面.サーフェス())?;
        // 索引の機能は選定が候補を絞る条件として見ており、ここへ来た時点で選ばれた1台は満たしている。
        // ここで読むのは、その1台の表容量に効く上限だけである。
        let ディスクリプタ索引上限 = vulkan::descriptor_indexing::上限を採取する(instance, physical_device);
        let 大点描画対応 = vulkan::physical_device::大きな点描画に対応するか(instance, physical_device);
        let 実表示計測状況 = vulkan::present_timing::調べる(instance, physical_device, 実表示計測要求);
        let (device, queue) = vulkan::device::生成する(instance, physical_device, キューファミリ添字, 大点描画対応, 実表示計測状況)?;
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
