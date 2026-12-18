//! @explain @purpose GPU上のバッファを32ビット語の列としてホストへ開く局面。呼ばれるのは検収の実行が求めたときだけであり、
//! 本番のフレーム経路は1度も通らない(送り込みの向きは構築のたびに走るため、呼び出し頻度が違う)。
//!
//! 語で返すのは、同じバイト列に件数(符号なし整数)と補正段(単精度)が混じるためであり、意味づけは呼び出し元が持つ。

use ash::vk;

use super::ステージング経由の転送係;
use crate::error::レンダラーError;
use crate::vulkan::allocator::専用メモリ付きバッファ;

impl ステージング経由の転送係<'_> {
    /// @contract 前提: 呼び出し時点でGPUが読み戻し元のバッファを使用していないこと(device_wait_idle後)。
    pub(crate) fn try_バッファの語列をホストへ読み戻す(&self, 元: vk::Buffer, バイト数: u64) -> Result<Vec<u32>, レンダラーError> {
        let 受け皿 = self.確保係().try_読み戻し先のホスト可視バッファを確保する(バイト数, vk::BufferUsageFlags::TRANSFER_DST)?;
        let 結果 = self.try_受け皿へ写して語列を開く(&受け皿, 元, バイト数);
        受け皿.破棄する(self.論理デバイス());
        結果
    }

    fn try_受け皿へ写して語列を開く(&self, 受け皿: &専用メモリ付きバッファ, 元: vk::Buffer, バイト数: u64) -> Result<Vec<u32>, レンダラーError> {
        self.try_バッファ間をコピーする(元, 受け皿.バッファのハンドル(), バイト数)?;
        let 語数 = usize::try_from(バイト数 / 4).unwrap_or_else(|_| panic!("読み戻す語数がusizeに収まらない: {バイト数}"));
        受け皿.try_ホスト可視の32ビット語列を写し取る(self.論理デバイス(), 語数)
    }
}
