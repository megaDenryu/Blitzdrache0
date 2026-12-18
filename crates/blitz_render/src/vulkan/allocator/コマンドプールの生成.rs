//! @explain @purpose キューファミリ添字を受け取りVkCommandPoolを返す工程。キューファミリ1つへ命令を積むためのプールを作り、`スロットごとのコマンドバッファと描画完了フェンス`の組み立てが使う。
//!
//! プールからのコマンドバッファの割り当ては、プールを持つ資源型が`論理デバイス()`で行う。ここが持つのはプールの確保だけである。

use ash::vk;

use super::GPU資源の確保係;
use crate::error::レンダラーError;

impl GPU資源の確保係<'_> {
    /// @explain 割り当てたコマンドバッファを1本ずつリセットできるプールを作る。
    pub(crate) fn try_コマンドプールを生成する(&self, キューファミリ添字: u32) -> Result<vk::CommandPool, レンダラーError> {
        let プール生成情報 = vk::CommandPoolCreateInfo::default().flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER).queue_family_index(キューファミリ添字);
        // @safety 安全性: deviceは生成済みで有効。キューファミリ添字は選定済みの正当な値。
        Ok(unsafe { self.device.create_command_pool(&プール生成情報, None)? })
    }
}
