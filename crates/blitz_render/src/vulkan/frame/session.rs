//! フレーム1回ぶんのGPU命令を積んでいる最中のコマンドバッファ。担当する局面は「スロットのコマンドバッファへ積み込みを
//! 開始してから、記録を閉じて送信し提示するまで」であり、この型はその間だけ存在する。
//! 積む局面は`record`が、閉じて送信し提示する局面は`送信と提示`が、同じ型のメソッドとして持つ。
//!
//! 括りをクロージャで挟まずこの型で表すのは、何を積むかを書く側が制御を持ったまま直列の文で書けるようにするためである。
//!
//! 計測が有効なフレームは、積み始めにフレームのGPU時間の始まりのタイムスタンプを書き、閉じる直前に終わりのタイムスタンプを書く。
//! 始まりはパスのクエリのリセットより前に書き、終わりはグラフの終端のバリアより後に書く。フレームのGPU時間がリセットと最初と終端のバリアを含むようにするためである。
//! 最初のパスの始まりから最後のパスの終わりまでの差は、それらを区間の外に出すため、フレームのGPU時間に使わない(参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.6」)。

use ash::vk;

use super::environment::フレームの記録の実行環境;
use crate::error::レンダラーError;
use crate::vulkan::gpu命令の積み先::積み込みを開始したコマンドバッファ;
use crate::vulkan::graph::タイムスタンプの書き込み::タイムスタンプを書く;
use crate::vulkan::パス別gpu計測::{self, パスのクエリの割り当て};

/// 注意: `try_記録を閉じて送信し提示する`を呼ばずに捨てると勘定が戻らない。
/// 残りはレンダラーの破棄が`未送信が1本も残っていないことを確かめる`で見つけてpanicする。
/// `パスのクエリ`のプールは積み始めでリセットし、パス前後の書き込みはグラフの実行が行う。
#[must_use]
pub(crate) struct フレームのGPU命令を積むコマンドバッファ<'環境> {
    環境: &'環境 フレームの記録の実行環境,
    command_buffer: vk::CommandBuffer,
    パスのクエリ: Option<パスのクエリの割り当て>, // パス別GPU計測が有効なフレームだけ`Some`
}

impl<'環境> フレームのGPU命令を積むコマンドバッファ<'環境> {
    pub(super) fn try_積み始める(環境: &'環境 フレームの記録の実行環境, command_buffer: vk::CommandBuffer, クエリプール: Option<vk::QueryPool>) -> Result<Self, レンダラーError> {
        let begin_info = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        // 安全性: command_bufferはRESET_COMMAND_BUFFERフラグ付きプール由来で、
        // ここでの開始が暗黙的に前回の記録をリセットする。
        unsafe { 環境.論理デバイス().begin_command_buffer(command_buffer, &begin_info)? };
        環境.積み始めた1本を数える();
        let 積み込み = Self {
            環境,
            command_buffer,
            パスのクエリ: クエリプール.map(パスのクエリの割り当て::new),
        };
        積み込み.フレームの始まりを書いてパスのクエリをリセットする();
        Ok(積み込み)
    }

    /// 計測が有効なフレームで、フレームのGPU時間の2つのクエリをリセットして始まりを書き、続けてパスのクエリをリセットする。
    fn フレームの始まりを書いてパスのクエリをリセットする(&self) {
        let Some(割り当て) = &self.パスのクエリ else {
            return;
        };
        let pool = 割り当て.プール();
        let device = self.環境.論理デバイス();
        // 安全性: command_bufferは記録開始済みで、poolはこのスロット専用に生成済み。
        // 未リセットのクエリへの書き込みはVulkanの契約違反になるため、このフレームで書くクエリより前に必ずリセットする。
        unsafe { device.cmd_reset_query_pool(self.command_buffer, pool, パス別gpu計測::フレームの始まりのクエリの添字, 2) };
        タイムスタンプを書く(self.積み先(), pool, パス別gpu計測::フレームの始まりのクエリの添字);
        // 安全性: 同上。パスのクエリはプールの先頭から`パスのクエリの数`までであり、フレームの2つのクエリと重ならない。
        unsafe { device.cmd_reset_query_pool(self.command_buffer, pool, 0, パス別gpu計測::パスのクエリの数) };
    }

    /// 計測が有効なフレームで、フレームのGPU時間の終わりを書く。記録を閉じる直前に1度だけ呼ぶ。
    pub(super) fn フレームの終わりを書く(&self) {
        if let Some(割り当て) = &self.パスのクエリ {
            タイムスタンプを書く(self.積み先(), 割り当て.プール(), パス別gpu計測::フレームの終わりのクエリの添字);
        }
    }

    /// 積み先を組む材料。`gpu命令の積み先`が積み先を作るためだけに開ける口であり、返る参照はこの値を借りる。
    /// 記録を閉じて送信した後の積み先が残らないよう、`'環境`でなくこの値の借用へ縛る。
    pub(in crate::vulkan) fn 論理デバイス(&self) -> &ash::Device {
        self.環境.論理デバイス()
    }

    pub(in crate::vulkan) fn 積む先のコマンドバッファ(&self) -> vk::CommandBuffer {
        self.command_buffer
    }

    pub(super) fn 環境(&self) -> &'環境 フレームの記録の実行環境 {
        self.環境
    }

    /// グラフの実行器へ貸す、このコマンドバッファのパスのクエリの割り当て。
    pub(super) fn パスのクエリの割り当て(&self) -> Option<&パスのクエリの割り当て> {
        self.パスのクエリ.as_ref()
    }
}
