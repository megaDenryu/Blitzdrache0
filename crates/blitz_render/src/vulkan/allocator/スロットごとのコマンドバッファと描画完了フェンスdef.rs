//! @purpose @explain @contract @see フレームの命令を積む工程に使うコマンドプールと、進行中フレーム数ぶんのプライマリコマンドバッファと、それぞれのスロットの描画完了フェンス(`フレーム同期`)。
//! プールとバッファ列を1つの資源型にするのは、バッファがプールの破棄で暗黙に解放されるため、
//! 2つを別々に持ち回るとバッファだけが生き残った参照を作れてしまうためである。
//! フレーム同期も同じ型に持つのは、フェンスが同じスロットのコマンドバッファの描画の完了を表し、同じ寿命で作って消すためである。
//! 組み立てはこの型の関連関数`try_確保する`が持つ。プールの確保は`GPU資源の確保係`のメソッドで行い、コマンドバッファの割り当てとフレーム同期の作成は確保係が貸す論理デバイスで行う。
//! フレーム同期を作るのはここだけである。`フレーム同期::try_new`は`vulkan`の外から呼べないので、レンダラーが`フレーム同期::try_new`を直に呼ぶ経路は無い。
//! ただし、レンダラーは`try_確保する`でこの型の2つ目を作り、そのフェンスを待って`描画完了を待ち終えたスロット`を得られる。この経路は残っており、型では閉じていない。
//!
//! 参照: _doc/計画/ユビキタス言語/開発基盤/開発思想/確定した語.md「資源型」

use ash::vk;

use super::GPU資源の確保係;
use crate::error::レンダラーError;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::{フレーム同期, 進行中フレーム数};

pub(crate) struct スロットごとのコマンドバッファと描画完了フェンス {
    command_pool: vk::CommandPool,
    command_buffer一覧: [vk::CommandBuffer; 進行中フレーム数],
    フレーム同期: フレーム同期, // スロットごとの描画完了フェンス。同じ添字のコマンドバッファの描画の完了を表す
}

impl スロットごとのコマンドバッファと描画完了フェンス {
    /// @explain コマンドプールを作り、進行中フレーム数ぶんのコマンドバッファとフレーム同期をそろえる。
    /// 割り当てかフレーム同期の作成に失敗したら、作ったプールを破棄してからエラーを返す。割り当てたコマンドバッファはプールの破棄で解放される。
    pub(crate) fn try_確保する(確保係: &GPU資源の確保係<'_>, キューファミリ添字: u32) -> Result<Self, レンダラーError> {
        let command_pool = 確保係.try_コマンドプールを生成する(キューファミリ添字)?;
        let device = 確保係.論理デバイス();
        let 割り当てと同期 = try_進行中フレーム数ぶんのコマンドバッファを割り当てる(device, command_pool).and_then(|command_buffer一覧| Ok((command_buffer一覧, フレーム同期::try_new(device)?)));
        match 割り当てと同期 {
            Ok((command_buffer一覧, フレーム同期)) => Ok(Self {
                command_pool,
                command_buffer一覧,
                フレーム同期,
            }),
            Err(エラー) => {
                // @safety 安全性: command_poolは直前に生成したばかりで、まだどこにも渡していないためGPUは使用していない。割り当てたバッファはプールの破棄で解放される。
                unsafe { device.destroy_command_pool(command_pool, None) };
                Err(エラー)
            }
        }
    }

    pub(crate) fn スロットのコマンドバッファ(&self, 配列添字: usize) -> vk::CommandBuffer {
        self.command_buffer一覧[配列添字]
    }

    pub(crate) fn フレーム同期(&self) -> &フレーム同期 {
        &self.フレーム同期
    }

    /// @contract @external 注意: コマンドバッファはコマンドプールの破棄で暗黙に解放されるため、個別のfree_command_buffersは不要。
    /// 前提: 呼び出し元はGPU側の使用完了を保証している。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.フレーム同期.破棄する(device);
        // @safety 安全性: command_poolはSelfが唯一の所有者で、破棄時点でGPU側の使用完了を呼び出し元が保証する。
        unsafe { device.destroy_command_pool(self.command_pool, None) };
    }
}

fn try_進行中フレーム数ぶんのコマンドバッファを割り当てる(device: &GPUデバイス, command_pool: vk::CommandPool) -> Result<[vk::CommandBuffer; 進行中フレーム数], レンダラーError> {
    let 割り当て数 = u32::try_from(進行中フレーム数).unwrap_or_else(|_| panic!("進行中フレーム数がu32に収まらない"));
    let 割り当て情報 = vk::CommandBufferAllocateInfo::default().command_pool(command_pool).level(vk::CommandBufferLevel::PRIMARY).command_buffer_count(割り当て数);
    // @safety 安全性: command_poolは直前に生成済みで、このスコープの唯一の所有者は組み立て中の資源型である。
    let command_buffer一覧 = unsafe { device.allocate_command_buffers(&割り当て情報)? };
    let Ok(command_buffer一覧): Result<[vk::CommandBuffer; 進行中フレーム数], _> = command_buffer一覧.try_into() else {
        // @explain @external command_buffer_count(進行中フレーム数)を要求してVulkanが成功を返したのに
        // 要求数ぴったりで得られないのは、Vulkan実装がその契約を破っている状態であり回復不能。
        panic!("allocate_command_buffersが進行中フレーム数ぴったりのコマンドバッファを返さなかった");
    };
    Ok(command_buffer一覧)
}
