//! @explain @purpose @see 視点のシェーダー定数の資源。1つの視点のフレームシェーダー定数と、それをパスへ割り当てるセット(ビューとパスのセットset0と、粒子を使う起動の粒子のセット)を持つ。
//!
//! 3つを1つの型が持つのは、2つのセットがどちらもこの視点のシェーダー定数のバッファを結んでおり、定数より先に作れず、定数より後に破棄できないためである。
//! 作る途中で失敗したら、そこまでに作ったものをこの型が逆順に破棄してから返す。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「資源の持ち主を3つに分ける」

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::{シーンセットレイアウト, 共有ディスクリプタセット};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::particles::{粒子の視点ごとのセット, 粒子リソース};
use crate::vulkan::uniform::フレームシェーダー定数;

/// @explain 1つの視点のシェーダー定数と、それをパスへ割り当てるセット。
pub(in crate::renderer) struct 視点のシェーダー定数の資源 {
    シェーダー定数: フレームシェーダー定数,
    共有ディスクリプタ: 共有ディスクリプタセット, // ビューとパスのセット(set0)をスロットごとに1つ
    粒子のセット: Option<粒子の視点ごとのセット>, // 粒子を使う起動だけが`Some`
}

impl 視点のシェーダー定数の資源 {
    pub(in crate::renderer) fn try_new(確保係: &GPU資源の確保係<'_>, セットレイアウト: &シーンセットレイアウト, 粒子: Option<&粒子リソース>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let シェーダー定数 = フレームシェーダー定数::try_new(確保係)?;
        let 共有ディスクリプタ = 共有ディスクリプタセット::try_new(device, セットレイアウト, &シェーダー定数).inspect_err(|_| シェーダー定数.破棄する(device))?;
        let 粒子のセット = 粒子.map(|粒子| 粒子.try_視点ごとのセットを作る(device, &シェーダー定数)).transpose().inspect_err(|_| {
            共有ディスクリプタ.破棄する(device);
            シェーダー定数.破棄する(device);
        })?;
        Ok(Self {
            シェーダー定数,
            共有ディスクリプタ,
            粒子のセット,
        })
    }

    pub(in crate::renderer) fn シェーダー定数(&self) -> &フレームシェーダー定数 {
        &self.シェーダー定数
    }

    pub(in crate::renderer) fn 共有ディスクリプタ(&self) -> &共有ディスクリプタセット {
        &self.共有ディスクリプタ
    }

    pub(in crate::renderer) fn 粒子のセット(&self) -> Option<&粒子の視点ごとのセット> {
        self.粒子のセット.as_ref()
    }

    /// @explain @contract 粒子のセット・ビューとパスのセット・シェーダー定数の順に、作った順の逆に破棄する。
    /// 前提: この視点を使った送信がGPUで終わっている。
    pub(in crate::renderer) fn 破棄する(&self, device: &GPUデバイス) {
        if let Some(粒子のセット) = &self.粒子のセット {
            粒子のセット.破棄する(device);
        }
        self.共有ディスクリプタ.破棄する(device);
        self.シェーダー定数.破棄する(device);
    }
}
