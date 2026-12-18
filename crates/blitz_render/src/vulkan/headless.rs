//! @explain @purpose @contract @external ウインドウを持たないGPU環境。インスタンス・物理デバイス・論理デバイス・コンピュートキュー・コマンドプールと、
//! 検証層の有効化のまとまりだけを持つ。
//!
//! 提示のためのGPUの装置と別に持つのは、あちらの生成がメインのウインドウの描画面へ提示できることを物理デバイスの選定の要件にしており、
//! ウインドウの無い場面では組み立てられないためである。こちらは描画も提示もせず、コンピュートの
//! 計算の発行と読み戻しだけを行う。使うのは大気のベイク済み画像の読み戻し検査であり、本番の描画経路は通らない。
//!
//! 注意: 破棄の順序はコマンドプール→論理デバイス→メッセンジャー→インスタンスである。この順序をこの型の内部に閉じる。
//! 注意: 検証カウンタはインスタンス破棄より後に読む。破棄そのものが発する指摘も件数へ含めるためである。
//! 注意: `entry`は値としては読まれないが、破棄まで保持し続けることに意味がある。
//! ash::Entryを破棄するとVulkanローダーがアンロードされ得るため、instance/deviceより先に破棄してはならない。

#[path = "headless/create.rs"]
mod create;
#[path = "headless/select.rs"]
mod select;
#[path = "headless/session.rs"]
mod session;
#[path = "headless/validation.rs"]
mod validation;
#[path = "headless/送信の完了を待ち終えたウインドウなしの環境def.rs"]
pub(in crate::vulkan) mod 送信の完了を待ち終えたウインドウなしの環境def;

use ash::vk;

pub(crate) use session::GPU命令を積む一時コマンドバッファ;

use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::{フレームスロット添字, 描画完了を待ち終えたスロット};
use crate::vulkan::未送信のコマンドバッファ数::未送信のコマンドバッファ数;
use crate::検証カウンタdef::{検証カウンタ, 検証層の状況};
use 送信の完了を待ち終えたウインドウなしの環境def::送信の完了を待ち終えたウインドウなしの環境;

pub(crate) struct ウインドウなし実行GPU環境 {
    #[allow(dead_code)]
    entry: ash::Entry, // 注意: 破棄順(ファイル冒頭)を守るためだけに保持する。
    検証: validation::検証つきインスタンス,
    検証カウンタ: 検証カウンタ,
    physical_device: vk::PhysicalDevice,
    メモリプロパティ: vk::PhysicalDeviceMemoryProperties, // 作るときに1回だけ読んだメモリの性質。資源の確保係が借りる
    device: GPUデバイス,
    queue: vk::Queue,
    キューファミリ添字: u32,
    command_pool: vk::CommandPool,
    未送信のコマンドバッファ数: 未送信のコマンドバッファ数,
}

impl ウインドウなし実行GPU環境 {
    pub(crate) fn device(&self) -> &GPUデバイス {
        &self.device
    }

    /// @explain @contract 検証層を有効にできたかどうか。呼び出し元はこの値を報告へ出す義務を持つ。
    pub(crate) fn 検証層の状況(&self) -> 検証層の状況 {
        self.検証.状況
    }

    /// @explain @contract 指摘の件数を数えるカウンタ。破棄より後に読むため、破棄する前に複製を持ち出す。
    pub(crate) fn 検証カウンタを複製する(&self) -> 検証カウンタ {
        self.検証カウンタ.clone()
    }

    /// @explain @purpose @contract GPU資源を確保する道具を貸す。ウインドウのある実行と同じ形で確保を頼めるようにするためである。メモリの性質は作るときに読んだものを貸すだけであり、Vulkanへ問い合わせない。
    pub(crate) fn 資源の確保係を貸す(&self) -> crate::vulkan::allocator::GPU資源の確保係<'_> {
        crate::vulkan::allocator::GPU資源の確保係::new(&self.device, &self.メモリプロパティ)
    }

    /// @explain @coupled GPUタイムスタンプ計測の前提。戻り値は、選んだキューファミリでタイムスタンプが有効かと、1tickあたりのナノ秒である。
    /// 提示側(`gpuの装置::物理デバイス問い合わせdef`)と同じ問い合わせであり、ウインドウの無い計測でも同じ計器を用意するために要る。
    pub(crate) fn タイムスタンプ計測条件を調べる(&self) -> (bool, f32) {
        let instance = &self.検証.instance;
        // @safety 安全性: instance・physical_deviceは生成済み・選定済みで有効。
        let ファミリ一覧 = unsafe { instance.get_physical_device_queue_family_properties(self.physical_device) };
        let 添字 = usize::try_from(self.キューファミリ添字).unwrap_or_else(|_| panic!("キューファミリ添字がusizeに収まらない"));
        let 対応か = ファミリ一覧.get(添字).is_some_and(|性質| 性質.timestamp_valid_bits > 0);
        // @safety 安全性: 同上。
        let 性質 = unsafe { instance.get_physical_device_properties(self.physical_device) };
        (対応か, 性質.limits.timestamp_period)
    }

    /// @explain @contract ステージング経由の転送に使う転送実行環境を、この環境のキューで作る。返る環境の破棄は呼び出し元が行う。
    pub(crate) fn try_転送実行環境を生成する(&self) -> Result<crate::vulkan::transfer::転送実行環境, crate::error::レンダラーError> {
        crate::vulkan::transfer::転送実行環境::try_new(&self.device, self.queue, self.キューファミリ添字)
    }

    /// @contract 一時コマンドバッファを1本確保して積み込みを開始する。
    /// 返る値は`try_送信して完了を待つ`で必ず閉じる。閉じないまま捨てると`破棄する`が止める。
    pub(crate) fn try_gpu命令を積み始める(&self) -> Result<GPU命令を積む一時コマンドバッファ<'_>, crate::error::レンダラーError> {
        GPU命令を積む一時コマンドバッファ::try_積み始める(self)
    }

    /// @explain @contract この環境を、送信の外でGPUがこの環境の資源を読んでいないことを示す値として扱う。送信のたびに完了を待つこの環境だけが、この値を作れる。
    /// ホスト可視のメモリへ書き込む関数はこの値を引数に取る。`try_送信して完了を待つ`が Err を返した後は呼ばない(GPU がまだ動いていることがある)。
    pub(crate) fn as送信の完了を待ち終えた環境(&self) -> 送信の完了を待ち終えたウインドウなしの環境<'_> {
        送信の完了を待ち終えたウインドウなしの環境::new()
    }

    /// @contract スロットの添字から`描画完了を待ち終えたスロット`を作る。この環境は送信のたびに完了を待つので、送信していない間はどのスロットもGPUに読まれていない。
    /// `try_送信して完了を待つ`が Err を返した後は呼ばない(GPU がまだ動いていることがある)。
    pub(in crate::vulkan) fn to描画完了を待ち終えたスロット(&self, 添字: フレームスロット添字) -> 描画完了を待ち終えたスロット {
        描画完了を待ち終えたスロット::from送信の完了を待ち終えたウインドウなしの環境とスロットの添字(&self.as送信の完了を待ち終えた環境(), 添字)
    }

    /// @contract 前提: 呼び出し元はGPUの全作業の完了を待っており(`try_送信して完了を待つ`が送信ごとに待つ)、
    /// この環境で確保した資源をすべて破棄済みである。残っていれば`全メモリ解放を確認する`が止める。
    pub(crate) fn 破棄する(&self) {
        self.未送信のコマンドバッファ数.未送信が1本も残っていないことを確かめる();
        self.device.全メモリ解放を確認する();
        // @safety 安全性: どのハンドルもSelfが唯一の所有者であり、破棄時点でGPU側の使用が完了している。
        unsafe {
            self.device.destroy_command_pool(self.command_pool, None);
            self.device.destroy_device(None);
        }
        self.検証.破棄する();
    }
}
