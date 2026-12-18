//! @explain @purpose 1つの視点のクラスタの選別が束縛する生成側のセットと、そのセットが結んだ格子と光添字列のハンドルのコピーを、スロットごとに持つ型。
//! 視点ごとの描画資源が持つ。結ぶバッファがその視点の照明問い合わせ資源束のものであり、別の視点のセットを使うと別の視点の格子へ書くためである。
//! セットのレイアウトとパイプラインは全視点で共有し、`クラスタ選別の資源`が持つ。

use ash::vk;

use super::descriptor::クラスタ選別のディスクリプタ;
use crate::error::レンダラーError;
use crate::vulkan::descriptor::{宣言から作ったセットレイアウト, 照明問い合わせのバッファ組};

pub(super) struct クラスタ選別のスロット束縛 {
    pub(super) セット: vk::DescriptorSet,
    pub(super) 格子: vk::Buffer,
    pub(super) 光添字列: vk::Buffer,
}

pub(crate) struct クラスタ選別の視点ごとの束縛 {
    ディスクリプタ: クラスタ選別のディスクリプタ,
    スロットごとの束縛: Vec<クラスタ選別のスロット束縛>,
}

impl クラスタ選別の視点ごとの束縛 {
    pub(super) fn try_new(device: &ash::Device, レイアウト: &宣言から作ったセットレイアウト<4>, バッファ組一覧: &[照明問い合わせのバッファ組]) -> Result<Self, レンダラーError> {
        let ディスクリプタ = クラスタ選別のディスクリプタ::try_new(device, レイアウト, バッファ組一覧)?;
        let スロットごとの束縛 = バッファ組一覧
            .iter()
            .enumerate()
            .map(|(添字, 組)| クラスタ選別のスロット束縛 {
                セット: ディスクリプタ.スロットのセットのハンドル(添字),
                格子: 組.クラスタ格子,
                光添字列: 組.クラスタ光添字列,
            })
            .collect();
        Ok(Self {
            ディスクリプタ, スロットごとの束縛
        })
    }

    pub(super) fn スロット(&self, 添字: usize) -> &クラスタ選別のスロット束縛 {
        &self.スロットごとの束縛[添字]
    }

    /// @contract 前提: GPUの全作業の完了待ちは呼び出し元が済ませている。セットのレイアウトを持つ`クラスタ選別の資源`より先に破棄する。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        self.ディスクリプタ.破棄する(device);
    }
}
