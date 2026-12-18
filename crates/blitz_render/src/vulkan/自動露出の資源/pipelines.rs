//! @explain @purpose @external 自動露出の2本のコンピュートパイプラインとそのレイアウトの組。担当するのは、2本を同じセットレイアウトの上に順に作り、
//! 途中で失敗したらそこまでのハンドルを逆順に破棄することである。どちらのエントリがどれだけの即時定数を持つかは`layout`が持つ。
//! 持ち主はレンダラーであり、全視点で共有する。レンダラーの生成のときに1度だけ作り、視点の中間画像の寸法が変わっても作り直さない。
//!
//! セットのレイアウトをここでも作るのは、パイプラインのレイアウトを視点より先に作るためである。視点ごとのセットは視点ごとの`自動露出のディスクリプタ`が自分のレイアウトから割り当てる。
//! 2つのレイアウトは同じ`束縛の宣言`から作るため同じ定義であり、Vulkan は同じ定義のセットのレイアウトから割り当てたセットをこのパイプラインのレイアウトへ結ぶことを許す。

#[path = "pipelines/layout.rs"]
mod layout;

use ash::vk;

use super::descriptor::束縛の宣言;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::宣言から作ったセットレイアウト;
use crate::コンピュートシェーダーdef::コンピュートシェーダー;
use crate::自動露出::自動露出のシェーダー;

pub(crate) struct 自動露出のパイプライン {
    セットレイアウト: 宣言から作ったセットレイアウト<4>,
    pub(crate) 集計: vk::Pipeline,
    pub(crate) 集計レイアウト: vk::PipelineLayout,
    pub(crate) 導出: vk::Pipeline,
    pub(crate) 導出レイアウト: vk::PipelineLayout,
}

impl 自動露出のパイプライン {
    /// @contract 呼び出しタイミング: レンダラーの生成のときの1回だけ。途中で失敗したら、そこまでに作ったものを逆順に破棄してから返す。
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, シェーダー: &自動露出のシェーダー) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let セットレイアウト = 束縛の宣言.try_セットレイアウトを確保する(device)?;
        let 集計レイアウト = match layout::try_集計のレイアウトを作る(device, セットレイアウト.レイアウトのハンドル()) {
            Ok(値) => 値,
            Err(エラー) => {
                セットレイアウト.破棄する(device);
                return Err(エラー);
            }
        };
        match try_集計パイプラインと導出レイアウトと導出パイプラインを作る(確保係, セットレイアウト.レイアウトのハンドル(), &シェーダー.集計シェーダー, &シェーダー.導出と適応, 集計レイアウト)
        {
            Ok((集計, 導出, 導出レイアウト)) => Ok(Self {
                セットレイアウト,
                集計,
                集計レイアウト,
                導出,
                導出レイアウト,
            }),
            Err(エラー) => {
                // @safety 安全性: 集計レイアウトはこのスコープの唯一の所有者で、以降使用しない。
                unsafe { device.destroy_pipeline_layout(集計レイアウト, None) };
                セットレイアウト.破棄する(device);
                Err(エラー)
            }
        }
    }

    /// @safety 安全性: 各ハンドルはSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        unsafe {
            device.destroy_pipeline(self.導出, None);
            device.destroy_pipeline_layout(self.導出レイアウト, None);
            device.destroy_pipeline(self.集計, None);
            device.destroy_pipeline_layout(self.集計レイアウト, None);
        }
        self.セットレイアウト.破棄する(device);
    }
}

fn try_集計パイプラインと導出レイアウトと導出パイプラインを作る(
    確保係: &GPU資源の確保係<'_>,
    セットレイアウト: vk::DescriptorSetLayout,
    集計シェーダー: &コンピュートシェーダー,
    導出シェーダー: &コンピュートシェーダー,
    集計レイアウト: vk::PipelineLayout,
) -> Result<(vk::Pipeline, vk::Pipeline, vk::PipelineLayout), レンダラーError> {
    let device = 確保係.論理デバイス();
    let 集計 = 確保係.try_コンピュートパイプラインを生成する(集計レイアウト, 集計シェーダー.コード(), c"computeMain")?;
    let 導出レイアウト = match layout::try_導出のレイアウトを作る(device, セットレイアウト) {
        Ok(レイアウト) => レイアウト,
        Err(エラー) => {
            // @safety 安全性: 集計パイプラインはこのスコープの唯一の所有者で、以降使用しない。
            unsafe { device.destroy_pipeline(集計, None) };
            return Err(エラー);
        }
    };
    match 確保係.try_コンピュートパイプラインを生成する(導出レイアウト, 導出シェーダー.コード(), c"computeMain") {
        Ok(導出) => Ok((集計, 導出, 導出レイアウト)),
        Err(エラー) => {
            // @safety 安全性: 導出レイアウトと集計パイプラインはこのスコープの唯一の所有者で、以降使用しない。
            unsafe {
                device.destroy_pipeline_layout(導出レイアウト, None);
                device.destroy_pipeline(集計, None);
            }
            Err(エラー)
        }
    }
}
