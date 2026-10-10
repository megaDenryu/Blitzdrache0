//! instanceを作ってから論理デバイスを作り終えるまでの、組み立て途中のGPU環境。担当するのは、この途中で生成が失敗したときに、それまでに作った子(描画面・メッセンジャー)とinstanceを、完成した環境の破棄と同じ順で片付けることである。
//! 片付けの順は`destroy`の`インスタンスの子とインスタンスを破棄する`の1か所が持ち、この型と`GPU環境::破棄する`の両方がそれを使う。
//! entryは、子とinstanceの破棄が終わるまでVulkanローダーを保持するため、この型が持ち続けて完成した環境へ渡す。

use std::sync::Arc;

use super::GPU環境;
use super::create::選んだ物理デバイスと作った論理デバイス;
use super::destroy::インスタンスの子とインスタンスを破棄する;
use crate::error::レンダラーError;
use crate::present_display::実表示計測要求;
use crate::renderer::ウィンドウのハンドルの元;
use crate::validation_counter::検証カウンタ;
use crate::vulkan::debug_messenger::デバッグメッセンジャー;
use crate::vulkan::surface::ウィンドウに結び付く描画面;

pub(super) struct 組み立て途中のGPU環境 {
    entry: ash::Entry,
    instance: ash::Instance,
    メッセンジャー: Option<デバッグメッセンジャー>, // デバッグビルドで作った後にだけSomeになる
}

impl 組み立て途中のGPU環境 {
    pub(super) fn new(entry: ash::Entry, instance: ash::Instance) -> Self {
        Self { entry, instance, メッセンジャー: None }
    }

    // メッセンジャー→描画面→論理デバイスの順に作る。どの段で失敗しても、それまでに作った子とinstanceを破棄してから失敗を返す。
    pub(super) fn try_環境を完成させる(
        mut self,
        デバッグ有効か: bool,
        表示ハンドル: raw_window_handle::RawDisplayHandle,
        ハンドルの元: Arc<dyn ウィンドウのハンドルの元>,
        検証カウンタ: &検証カウンタ,
        実表示計測要求: 実表示計測要求,
    ) -> Result<GPU環境, レンダラーError> {
        if デバッグ有効か {
            let メッセンジャー = self.try_失敗したら片付ける(デバッグメッセンジャー::try_new(&self.entry, &self.instance, 検証カウンタ), None)?;
            self.メッセンジャー = Some(メッセンジャー);
        }
        let 描画面 = self.try_失敗したら片付ける(ウィンドウに結び付く描画面::try_new(&self.entry, &self.instance, 表示ハンドル, ハンドルの元), None)?;
        let デバイス = self.try_失敗したら片付ける(選んだ物理デバイスと作った論理デバイス::try_選んで作る(&self.instance, &描画面, 実表示計測要求), Some(&描画面))?;
        Ok(self.into完成した環境(描画面, デバイス))
    }

    // 失敗のときだけ、作った子とinstanceを破棄する。破棄した後のこの値は捨てられるだけであり、ash::Instanceは捨てられても何も呼ばない。
    fn try_失敗したら片付ける<値>(&self, 結果: Result<値, レンダラーError>, 作った描画面: Option<&ウィンドウに結び付く描画面>) -> Result<値, レンダラーError> {
        if 結果.is_err() {
            インスタンスの子とインスタンスを破棄する(&self.instance, self.メッセンジャー.as_ref(), 作った描画面);
        }
        結果
    }

    fn into完成した環境(self, 描画面: ウィンドウに結び付く描画面, デバイス: 選んだ物理デバイスと作った論理デバイス) -> GPU環境 {
        let swapchain_loader = ash::khr::swapchain::Device::new(&self.instance, &デバイス.device);
        GPU環境 {
            entry: self.entry,
            instance: self.instance,
            デバッグメッセンジャー: self.メッセンジャー,
            描画面,
            physical_device: デバイス.physical_device,
            device: デバイス.device,
            queue: デバイス.queue,
            キューファミリ添字: デバイス.キューファミリ添字,
            swapchain_loader,
            実表示計測状況: デバイス.実表示計測状況,
            ディスクリプタ索引上限: デバイス.ディスクリプタ索引上限,
        }
    }
}
