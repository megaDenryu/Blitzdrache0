//! UIテクスチャ1枚ぶんのディスクリプタセットの割り当てと書き込みと個別解放。どのプールにも空きが無ければ、割り当ての前にプールを1つ足す。
//! 呼ばれるのは台帳への登録と削除のたびであり、レイアウトとサンプラーを確保する局面とは呼び出し頻度が違う。

use ash::vk;

use super::uiテクスチャのセットのプールdef::UIテクスチャのセットのプール;
use super::{UIテクスチャのディスクリプタ資源, 割り当てたUIテクスチャのセット};
use crate::error::レンダラーError;
use crate::uiテクスチャの補間def::UIテクスチャの補間;
use crate::vulkan::descriptor::結ぶ現物;
use crate::vulkan::ui::texture::UIテクスチャ;

impl UIテクスチャのディスクリプタ資源 {
    /// テクスチャの画像を、指定の補間に合うサンプラーと一緒に読むセットを割り当てて書き込む。
    pub(crate) fn try_テクスチャのセットを割り当てて書き込む(
        &mut self, device: &ash::Device, テクスチャ: &UIテクスチャ, 補間: UIテクスチャの補間
    ) -> Result<割り当てたUIテクスチャのセット, レンダラーError> {
        let プールの番号 = self.try_空きのあるプールの番号(device)?;
        let セット = self.プールlist[プールの番号].try_セットを割り当てる(device, &self.layout)?;
        セット.書き込み先(device).並びの位置ごとに結ぶ([結ぶ現物::サンプラー付きの画像 {
            ビュー: テクスチャ.image_view,
            サンプラー: self.サンプラー.補間に合うサンプラー(補間),
            レイアウト: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        }]);
        Ok(割り当てたUIテクスチャのセット::new(セット.セットのハンドル(), プールの番号))
    }

    /// 前提: 破棄時点でGPU側の使用が完了していることを呼び出し元(進行中フレーム数ぶんの破棄待ちか、GPUの全作業の完了を待った破棄)が保証する。
    pub(crate) fn セットを解放する(&mut self, device: &ash::Device, セット: 割り当てたUIテクスチャのセット) {
        self.プールlist[セット.プールの番号()].セットを返す(device, セット.セットのハンドル());
    }

    // 空きのあるプールのうち最初のものの番号。どれにも空きが無ければプールを1つ足し、その番号を返す。
    fn try_空きのあるプールの番号(&mut self, device: &ash::Device) -> Result<usize, レンダラーError> {
        if let Some(番号) = self.プールlist.iter().position(UIテクスチャのセットのプール::空きがあるか) {
            return Ok(番号);
        }
        self.プールlist.push(UIテクスチャのセットのプール::try_new(device)?);
        Ok(self.プールlist.len() - 1)
    }
}
