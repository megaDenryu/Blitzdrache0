//! @explain @contract @purpose @external @see GPUの装置。GPUへ命令を送るための窓口であり、すべてのウインドウとすべての視点が共有する不変ハンドルの組: ローダー・インスタンス・検証層のメッセンジャー・
//! 物理デバイス・論理デバイス・グラフィックスキュー・スワップチェーンローダー。
//! どのハンドルも生成後に変更されず、破棄はvkDestroyDevice→メッセンジャー→vkDestroyInstanceという1つの順序制約を共有するため、その順序をこの型の内部に閉じる。
//! ウインドウの描画面はこの組に入れない。描画面はウインドウごとに作って消すものであり、ウインドウの描画先が持つ(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断22」)。
//! 物理デバイスの選定はメインのウインドウの描画面へ提示できることを要件にするため、生成はinstanceの直後にメインのウインドウの描画面を作り、それを選定へ貸してから論理デバイスを作る。作った描画面は装置と一緒に返し、呼び出し側がウインドウの描画先へ渡す。
//! 生成と装置を材料にする資源の生成は`create`、メインでないウインドウの描画面の生成は`メインでないウインドウの描画面`、論理デバイスを作り終えるまでの途中の失敗の片付けは`組み立て途中のgpuの装置def`、破棄は`destroy`、物理デバイスへの問い合わせは`物理デバイス問い合わせdef`が担う。
//!
//! `entry`はフィールドとして値が読まれることはないが、破棄まで保持し続けることに意味がある。ash::Entryを破棄すると
//! Vulkanローダー(vulkan-1.dll)がアンロードされ得るため、instance/deviceの関数ポインタが無効化される前に
//! entryを先に破棄してはならない。
//! `実表示計測状況`は論理デバイス生成時に実表示計測の2拡張を有効化したかの判定結果である。有効化していない拡張の関数を
//! 呼ばせないため、判定と実表示計測の生成をこの型で結び付ける。
//! `全作業の完了を待った回数`は内部可変の数であり、待機メソッドが`&self`のまま数えられるよう`Cell`で持つ。
//! `ディスクリプタ索引上限`は選定した物理デバイスから取得した、索引化した材質テクスチャ表の容量に効く上限である。
//! デバイスが変われば変わる値であり、デバイスと同じ寿命でここに保持する。`gpuの名前`と`メモリプロパティ`も選定した物理デバイスから生成時に1回だけ読み、同じ寿命で保持する。
//! `メモリプロパティ`を持つのは、資源の確保係を貸すたびにVulkanへ問い合わせないためである。確保係はこの欄を借りる。
//!
//! 注意: 寸法変更で作り直す資源(スワップチェーン・深度バッファ・提示同期)はこの組に入れない。
//! 作り直す寿命が異なるため、混ぜるとこの型の破棄の途中にvkDestroyDeviceが挟まる。

#[path = "gpuの装置/create.rs"]
mod create;
#[path = "gpuの装置/destroy.rs"]
mod destroy;
#[path = "gpuの装置/メインでないウインドウの描画面.rs"]
mod メインでないウインドウの描画面;
#[path = "gpuの装置/物理デバイス問い合わせdef.rs"]
mod 物理デバイス問い合わせdef;
#[path = "gpuの装置/組み立て途中のgpuの装置def.rs"]
mod 組み立て途中のgpuの装置def;

use ash::vk;

use crate::error::レンダラーError;
use crate::gpuの名前def::GPUの名前;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::デバッグメッセンジャー::デバッグメッセンジャー;
use crate::ディスクリプタ索引上限def::ディスクリプタ索引上限;
use crate::実表示時刻計測::実表示計測状況;

pub(crate) use create::GPUの装置とメインの描画面;
pub(crate) use 物理デバイス問い合わせdef::物理デバイス問い合わせ;

pub(crate) struct GPUの装置 {
    #[allow(dead_code)]
    entry: ash::Entry, // 注意: instance/deviceより先に破棄してはならない
    instance: ash::Instance,
    デバッグメッセンジャー: Option<デバッグメッセンジャー>,
    physical_device: vk::PhysicalDevice,
    device: GPUデバイス,
    queue: vk::Queue,
    キューファミリ添字: u32,
    swapchain_loader: ash::khr::swapchain::Device,
    実表示計測状況: 実表示計測状況,                       // 実表示計測の2拡張を有効化したかの判定結果
    ディスクリプタ索引上限: ディスクリプタ索引上限,       // 材質テクスチャ表の容量に効く物理デバイスの上限
    gpuの名前: GPUの名前,                                 // 選定した物理デバイスのドライバが報告する名前
    メモリプロパティ: vk::PhysicalDeviceMemoryProperties, // 選定した物理デバイスのメモリの性質。資源の確保係が借りる
    全作業の完了を待った回数: std::cell::Cell<u64>,       // 生成してからGPUの全作業の完了を待った回数。描画の結果がフレームごとの差を知らせる
}

impl GPUの装置 {
    pub(crate) fn device(&self) -> &GPUデバイス {
        &self.device
    }

    pub(crate) fn queue(&self) -> vk::Queue {
        self.queue
    }

    /// @explain 選定した物理デバイスから取得した上限。印字の書式は上位層が決めるため、値だけを渡す。
    pub(crate) fn ディスクリプタ索引上限(&self) -> ディスクリプタ索引上限 {
        self.ディスクリプタ索引上限
    }

    /// @explain 選定した物理デバイスのドライバが報告する名前。
    pub(crate) fn gpuの名前(&self) -> &GPUの名前 {
        &self.gpuの名前
    }

    /// @explain 選定済みキューファミリの添字。コマンドプールと転送環境の生成に要る。
    pub(crate) fn キューファミリ添字(&self) -> u32 {
        self.キューファミリ添字
    }

    /// @explain スワップチェーンの破棄と提示に貸す。生成時は`try_スワップチェーンを作る`が内部で渡すため呼び出し元からは不要。
    pub(crate) fn swapchain_loader(&self) -> &ash::khr::swapchain::Device {
        &self.swapchain_loader
    }

    pub(crate) fn 物理デバイス問い合わせ(&self) -> 物理デバイス問い合わせ<'_> {
        物理デバイス問い合わせ::new(&self.instance, self.physical_device)
    }

    /// @explain @purpose GPU資源を確保する道具を貸す。論理デバイスとメモリ性質をこの装置が持ち続けるため、
    /// 確保を頼む側はこの2つを引数で運ばずに済む。メモリ性質は装置を作るときに読んだものを貸すだけであり、Vulkanへ問い合わせない。
    pub(crate) fn 資源の確保係を貸す(&self) -> GPU資源の確保係<'_> {
        GPU資源の確保係::new(&self.device, &self.メモリプロパティ)
    }

    /// @explain @contract @purpose GPU上の全作業の完了を待つ。使用中リソースの破棄による検証層のエラーを避けるため、
    /// 資源の破棄・差し替えの前に呼ぶ。
    /// 待った回数を数えるのは、1つの視点やウインドウの作り直しがほかの描画を止めていないことを、レンダラーが描画の結果で知らせるためである。
    pub(crate) fn try_gpuの全作業完了を待つ(&self) -> Result<(), レンダラーError> {
        self.全作業の完了を待った回数.set(self.全作業の完了を待った回数.get() + 1);
        // @safety 安全性: deviceはSelfが唯一の所有者で、待機の対象はこの装置へ投入した作業だけである。
        unsafe { self.device.device_wait_idle()? };
        Ok(())
    }

    /// @explain 生成してからGPUの全作業の完了を待った回数。
    pub(crate) fn 全作業の完了を待った回数(&self) -> u64 {
        self.全作業の完了を待った回数.get()
    }
}
