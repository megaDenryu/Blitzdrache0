//! シーンの処理位置が専有する合成深度の注入資源だけに触れる操作。担うのは、検収が焼いた深度1枚を据えることと、
//! そのフレームの転送パスへ渡す入力を差し出すことである。
//!
//! 触れるフィールドは`合成深度の注入`1つに限る。据える呼び出しはGPUが資源を使っていない時点で行われることを
//! 呼び出し元が保証し、この工程は古い資源を片付けてから新しい資源へ入れ替える。

use super::描画段階資源;
use crate::error::レンダラーError;
use crate::local_visibility::深度画像;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::depth_injection::{合成深度の注入, 合成深度の注入入力};

impl 描画段階資源 {
    /// 前提: 呼び出し元がGPUの全作業完了を待ってから呼ぶ(古い資源を破棄するため)。
    /// 深度画像の寸法が画面と一致することも呼び出し元が確かめている。
    pub(in crate::renderer) fn try_set合成深度の注入(&mut self, 確保係: &GPU資源の確保係<'_>, 深度画像: &深度画像) -> Result<(), レンダラーError> {
        let device = 確保係.論理デバイス();
        if let Some(古い) = self.合成深度の注入.take() {
            古い.破棄する(device);
        }
        self.合成深度の注入 = Some(合成深度の注入::try_new(確保係, 深度画像)?);
        Ok(())
    }

    /// 据えてあれば転送パスの入力を返す。据えていない実行では`None`であり、パスを1本も積まない。
    pub(in crate::renderer) fn 合成深度の注入入力(&self) -> Option<合成深度の注入入力> {
        self.合成深度の注入.as_ref().map(合成深度の注入::to描画入力)
    }
}
