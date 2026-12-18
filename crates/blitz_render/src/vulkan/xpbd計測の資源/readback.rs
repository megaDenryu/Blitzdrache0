//! @explain @purpose 位置とラグランジュ乗数の読み戻し。ホスト可視の受け皿を2本確保し、転送パスで点と乗数を写して、送信の完了後に読む。
//! コピーをパス宣言にするのは、最後の反復の書き込みとコピーの間のバリアをグラフの導出に任せるためである。

use ash::vk;

use super::XPBD計測の資源;
use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::graph::{グラフ, バッファハンドル, バッファ用途, パス宣言, パス種別};

pub(super) struct 読み戻しの受け皿 {
    位置: 専用メモリ付きバッファ,
    乗数: 専用メモリ付きバッファ,
    点の数: usize,
    拘束の数: usize,
}

impl 読み戻しの受け皿 {
    pub(super) fn try_確保する(確保係: &GPU資源の確保係<'_>, 点の数: u32, 拘束の数: u32) -> Result<Self, レンダラーError> {
        let 点の数 = to_usizeの件数(点の数);
        let 拘束の数 = to_usizeの件数(拘束の数);
        let 用途 = vk::BufferUsageFlags::TRANSFER_DST;
        let 位置 = 確保係.try_読み戻し先のホスト可視バッファを確保する(to_u64のバイト数(点の数 * 16), 用途)?;
        let 乗数 = match 確保係.try_読み戻し先のホスト可視バッファを確保する(to_u64のバイト数(拘束の数 * 4), 用途) {
            Ok(乗数) => 乗数,
            Err(エラー) => {
                位置.破棄する(確保係.論理デバイス());
                return Err(エラー);
            }
        };
        Ok(Self { 位置, 乗数, 点の数, 拘束の数 })
    }

    pub(super) fn コピーを積む<'a>(&'a self, グラフ: &mut グラフ<'a>, 点: バッファハンドル, 乗数: バッファハンドル) {
        let 点のバイト数 = to_u64のバイト数(self.点の数 * 16);
        let 乗数のバイト数 = to_u64のバイト数(self.拘束の数 * 4);
        let 位置のコピー先バッファ = self.位置.バッファのハンドル();
        let 乗数のコピー先バッファ = self.乗数.バッファのハンドル();
        グラフ.パスを積む(パス宣言::new(
            "XPBD読み戻し",
            Vec::new(),
            Vec::new(),
            vec![(点, バッファ用途::転送元), (乗数, バッファ用途::転送元)],
            Vec::new(),
            パス種別::転送,
            move |積み先と取り出し口| {
                let device = 積み先と取り出し口.積み先().論理デバイス();
                let command_buffer = 積み先と取り出し口.積み先().コマンドバッファ();
                // @safety 安全性: command_bufferは命令を積んでいる途中、転送元は用途の宣言からグラフがバリアを導き、受け皿は同じ長さで確保済みである。
                unsafe {
                    device.cmd_copy_buffer(command_buffer, 積み先と取り出し口.宣言済みのバッファを参照する(点), 位置のコピー先バッファ, &[vk::BufferCopy::default().size(点のバイト数)]);
                    device.cmd_copy_buffer(command_buffer, 積み先と取り出し口.宣言済みのバッファを参照する(乗数), 乗数のコピー先バッファ, &[vk::BufferCopy::default().size(乗数のバイト数)]);
                }
            },
        ));
    }

    /// @contract 前提: コピーの送信がフェンス待機で完了済みである。
    pub(super) fn try_読む(&self, device: &ash::Device) -> Result<(Vec<[f32; 4]>, Vec<f32>), レンダラーError> {
        let 位置のバイト列 = self.位置.try_ホスト可視のバイト列をコピーする(device, self.点の数 * 16)?;
        let 乗数のバイト列 = self.乗数.try_ホスト可視のバイト列をコピーする(device, self.拘束の数 * 4)?;
        let 位置 = 位置のバイト列.chunks_exact(16).map(|塊| [単精度(塊, 0), 単精度(塊, 4), 単精度(塊, 8), 単精度(塊, 12)]).collect();
        let 乗数 = 乗数のバイト列.chunks_exact(4).map(|塊| 単精度(塊, 0)).collect();
        Ok((位置, 乗数))
    }

    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        self.位置.破棄する(device);
        self.乗数.破棄する(device);
    }
}

impl XPBD計測の資源 {
    pub(super) fn try_読み戻しの受け皿を確保する(&self, 確保係: &GPU資源の確保係<'_>) -> Result<読み戻しの受け皿, レンダラーError> {
        読み戻しの受け皿::try_確保する(確保係, self.点の数, self.拘束の数)
    }
}

fn 単精度(塊: &[u8], 開始: usize) -> f32 {
    f32::from_le_bytes([塊[開始], 塊[開始 + 1], 塊[開始 + 2], 塊[開始 + 3]])
}

fn to_usizeの件数(値: u32) -> usize {
    usize::try_from(値).unwrap_or_else(|_| panic!("数がusizeに収まらない: {値}"))
}

fn to_u64のバイト数(値: usize) -> u64 {
    u64::try_from(値).unwrap_or_else(|_| panic!("バイト数がu64に収まらない: {値}"))
}
