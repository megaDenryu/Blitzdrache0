//! @explain @purpose @see 視点の照明の資源。1つの視点の照明を問い合わせる資源であり、多段影の画像と、照明問い合わせ資源束(set3とスロットごとの点光源の記録と格子のバッファ)と、その格子と光添字列を結んだクラスタの選別のセットを持つ。
//!
//! 3つを1つの型が持つのは、作る順が決まっていて(照明問い合わせのセットは多段影と共有の点光源の影を結び、選別のセットは照明問い合わせのバッファを結ぶ)、どれも同じ視点のカメラから決まる照明の答えを運ぶためである。
//! 作る途中で失敗したら、そこまでに作ったものをこの型が逆順に破棄してから返す。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「資源の持ち主を3つに分ける」

use crate::cascade::{多段, 影の一辺解像度};
use crate::error::{レンダラーError, 多段Error};
use crate::renderer::描画段階資源def::描画段階資源;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::シーンセットレイアウト;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::クラスタ選別の資源::クラスタ選別の視点ごとの束縛;
use crate::vulkan::シャドウマップ::シャドウマップ;
use crate::vulkan::影の資源の組::影の資源の組;
use crate::vulkan::点光源の影の立方体配列::点光源の影の立方体配列;
use crate::vulkan::照明問い合わせ資源::照明問い合わせ資源束;

pub(in crate::renderer) struct 視点の照明の資源 {
    多段影: シャドウマップ,
    照明問い合わせ: 照明問い合わせ資源束,             // 照明問い合わせのセット(set3)とスロットごとのバッファ
    クラスタ選別の束縛: クラスタ選別の視点ごとの束縛, // この視点の照明問い合わせ資源束の格子と光添字列を結んだ選別のセット
}

/// @explain 視点の照明の資源を作るのに要る、レンダラーの共有の資源の借用と多段影の一辺。
pub(in crate::renderer) struct 視点の照明の資源の生成要求<'a> {
    pub(in crate::renderer) 確保係: &'a GPU資源の確保係<'a>,
    pub(in crate::renderer) セットレイアウト: &'a シーンセットレイアウト,
    pub(in crate::renderer) 点光源の影: &'a 点光源の影の立方体配列,
    pub(in crate::renderer) 描画段階資源: &'a 描画段階資源,
    pub(in crate::renderer) 影の一辺: 影の一辺解像度,
}

impl 視点の照明の資源 {
    pub(in crate::renderer) fn try_new(要求: 視点の照明の資源の生成要求<'_>) -> Result<Self, レンダラーError> {
        let device = 要求.確保係.論理デバイス();
        let 多段影 = シャドウマップ::try_new(要求.確保係, 要求.影の一辺)?;
        let 影の資源 = 影の資源の組 {
            多段影: &多段影, 点光源の影: 要求.点光源の影
        };
        let 照明問い合わせ = 照明問い合わせ資源束::try_new(要求.確保係, 要求.セットレイアウト, 影の資源).inspect_err(|_| 多段影.破棄する(device))?;
        照明問い合わせ.遠方環境の画像を結ぶ(device, 要求.描画段階資源.遠方環境の束縛先());
        let クラスタ選別の束縛 = 要求
            .描画段階資源
            .try_クラスタ選別の視点ごとの束縛を作る(device, &照明問い合わせ.クラスタ選別が読むバッファ組を全スロットぶん返す())
            .inspect_err(|_| {
                照明問い合わせ.破棄する(device);
                多段影.破棄する(device);
            })?;
        Ok(Self {
            多段影, 照明問い合わせ, クラスタ選別の束縛
        })
    }

    pub(in crate::renderer) fn 照明問い合わせ(&self) -> &照明問い合わせ資源束 {
        &self.照明問い合わせ
    }

    pub(in crate::renderer) fn 多段影(&self) -> &シャドウマップ {
        &self.多段影
    }

    pub(in crate::renderer) fn クラスタ選別の束縛(&self) -> &クラスタ選別の視点ごとの束縛 {
        &self.クラスタ選別の束縛
    }

    /// @explain @contract 多段の構築が使った一辺と、この視点の多段影の一辺の一致を確認する。この2つは起動指定から作られる別々の経路で運ばれるため、型だけでは同じ値であることを保証できない。
    pub(in crate::renderer) fn check多段の一辺(&self, 多段: &多段) -> Result<(), 多段Error> {
        let 設定 = 多段.解像度().テクセル数();
        let 資源 = self.多段影.一辺().テクセル数();
        if 設定 == 資源 {
            return Ok(());
        }
        Err(多段Error::一辺解像度不一致 { 設定, 資源 })
    }

    /// @explain @contract 選別のセット・照明問い合わせ・多段影の順に、作った順の逆に破棄する。
    /// 前提: この視点を使った送信がGPUで終わっている。
    pub(in crate::renderer) fn 破棄する(&self, device: &GPUデバイス) {
        self.クラスタ選別の束縛.破棄する(device);
        self.照明問い合わせ.破棄する(device);
        self.多段影.破棄する(device);
    }
}
