//! グラフィックスパイプライン(dynamic rendering + 動的ビューポート/シザー)の生成・破棄。
//! 材質を読む描画族の本体生成は`material_family`、パイプラインレイアウトの確保と破棄は`layout`にあり、
//! この2つはレイアウトの所有を呼び出し元へ委ねる。自分のレイアウトを抱えたまま持ち回る布のような使い方は`パイプライン`が持つ。

#[path = "pipeline/create.rs"]
mod create;
#[path = "pipeline/depth_prepass_pipeline.rs"]
mod depth_prepass_pipeline;
#[path = "pipeline/layout.rs"]
mod layout;
#[path = "pipeline/material_family.rs"]
mod material_family;
#[path = "pipeline/グラフィックスパイプライン.rs"]
mod グラフィックスパイプライン;
#[path = "pipeline/シャドウパイプラインdef.rs"]
mod シャドウパイプラインdef;
#[path = "pipeline/点光源の影のパイプラインdef.rs"]
mod 点光源の影のパイプラインdef;
#[path = "pipeline/空パイプラインdef.rs"]
mod 空パイプラインdef;
#[path = "pipeline/空中遠近合成パイプラインdef.rs"]
mod 空中遠近合成パイプラインdef;
#[path = "pipeline/色パスの深度状態def.rs"]
mod 色パスの深度状態def;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::カメラ相対の基準原点::カメラ相対の基準原点;
use crate::シェーダーの組::シェーダー一式;

pub(crate) use layout::パイプラインレイアウト;
pub(crate) use material_family::材質描画族のパイプラインの生成係;
pub(crate) use シャドウパイプラインdef::シャドウパイプライン;
pub(crate) use 点光源の影のパイプラインdef::点光源の影のパイプライン;
pub(crate) use 空パイプラインdef::空パイプライン;
pub(crate) use 空中遠近合成パイプラインdef::空中遠近合成パイプライン;
pub(crate) use 色パスの深度状態def::色パスの深度状態;

/// このエンジンが描く全パイプラインの標本数。マルチサンプルは未採用であり、値を1箇所に置いて描画先の一意化と揃える。
pub(crate) const 描画の標本数: vk::SampleCountFlags = vk::SampleCountFlags::TYPE_1;

/// 自分のパイプラインレイアウトを抱えたまま持ち回るパイプライン。布の描画が使う。
pub(crate) struct パイプライン {
    pub(crate) handle: vk::Pipeline,
    layout: パイプラインレイアウト,
}

impl パイプライン {
    /// 布描画用の変種(判断54): 接線を宣言しない3属性の頂点入力で生成する。
    /// `ディスクリプタlayout一覧`のset1とset2は、布が読まない役割を表す空のレイアウトである。
    pub(crate) fn try_布用に生成する(
        確保係: &GPU資源の確保係<'_>, カラー形式: vk::Format, 深度形式: vk::Format, ディスクリプタlayout一覧: &[vk::DescriptorSetLayout], シェーダー: &シェーダー一式
    ) -> Result<Self, レンダラーError> {
        let layout = パイプラインレイアウト::try_確保する(確保係, ディスクリプタlayout一覧, カメラ相対の基準原点::プッシュ定数範囲())?;
        let 結果 = create::try_グラフィックスパイプラインを生成する(
            確保係,
            カラー形式,
            深度形式,
            描画の標本数,
            layout.レイアウトのハンドル(),
            シェーダー,
            グラフィックスパイプライン::頂点属性選択::布用,
            色パスの深度状態::より近いものを描いて書く,
        );
        match 結果 {
            Ok(handle) => Ok(Self { handle, layout }),
            Err(誤り) => {
                layout.破棄する(確保係.論理デバイス());
                Err(誤り)
            }
        }
    }

    /// ディスクリプタセットの束縛とプッシュ定数の積み込みへ渡す境界。
    pub(crate) const fn パイプラインレイアウトのハンドル(&self) -> vk::PipelineLayout {
        self.layout.レイアウトのハンドル()
    }

    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // 安全性: handleはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        unsafe { device.destroy_pipeline(self.handle, None) };
        self.layout.破棄する(device);
    }
}
