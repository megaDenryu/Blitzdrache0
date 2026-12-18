//! @explain @contract 5つのセットレイアウトと固定サンプラーを確保する局面。呼ばれるのはレンダラー生成時の1度だけである。
//! 途中で失敗したら、そこまでに確保したレイアウトとサンプラーをその場で破棄するため、
//! 部分的に生成されたレイアウト群は呼び出し元から見えない。

use ash::vk;

use super::シーンセットレイアウト;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::{ジオメトリと可視のセット, ビューとパスのセット, 材質のセット, 照明問い合わせのセット, 空のセット};
use crate::vulkan::texture::材質テクスチャ表のサンプラー::材質テクスチャ表のサンプラー;
use crate::vulkan::パイプライン台帳::照明束縛レイアウト;
use crate::vulkan::材質資源表::テクスチャ表レイアウト容量;

/// @explain 生成する5つのレイアウトの数。4つの役割に、役割を読まない位置を埋める空のレイアウトを足したものである。
const レイアウト数: usize = 5;

impl シーンセットレイアウト {
    /// @purpose @contract 材質テクスチャ表の要素数を受け取るのは、それがレイアウトの一部だからである。世代の内容ではこの値を変えない。
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, 表容量: テクスチャ表レイアウト容量, 照明束縛: 照明束縛レイアウト) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 材質サンプラー = 材質テクスチャ表のサンプラー::try_確保する(確保係)?;
        let 一覧 = match try_順に生成する(device, 表容量, 材質サンプラー.サンプラーのハンドル(), 照明束縛) {
            Ok(値) => 値,
            Err(エラー) => {
                材質サンプラー.破棄する(device);
                return Err(エラー);
            }
        };
        Ok(Self {
            材質サンプラー,
            材質テクスチャ表容量: 表容量,
            照明束縛,
            ビューとパス: 一覧[0],
            ジオメトリ: 一覧[1],
            材質: 一覧[2],
            照明問い合わせ: 一覧[3],
            空のレイアウト: 一覧[4],
        })
    }
}

fn try_順に生成する(
    device: &ash::Device, 表容量: テクスチャ表レイアウト容量, 材質サンプラー: vk::Sampler, 照明束縛: 照明束縛レイアウト
) -> Result<[vk::DescriptorSetLayout; レイアウト数], レンダラーError> {
    let mut 一覧 = [vk::DescriptorSetLayout::null(); レイアウト数];
    for 添字 in 0..レイアウト数 {
        match try_番号で生成する(device, 添字, 表容量, 材質サンプラー, 照明束縛) {
            Ok(値) => 一覧[添字] = 値,
            Err(エラー) => {
                for 生成済み in 一覧.iter().take(添字) {
                    // @safety 安全性: 生成途中のレイアウトはこのスコープの唯一の所有者で、以降使用しない。
                    unsafe { device.destroy_descriptor_set_layout(*生成済み, None) };
                }
                return Err(エラー);
            }
        }
    }
    Ok(一覧)
}

fn try_番号で生成する(
    device: &ash::Device, 添字: usize, 表容量: テクスチャ表レイアウト容量, 材質サンプラー: vk::Sampler, 照明束縛: 照明束縛レイアウト
) -> Result<vk::DescriptorSetLayout, レンダラーError> {
    match 添字 {
        0 => ビューとパスのセット::try_レイアウトを生成する(device),
        1 => ジオメトリと可視のセット::try_レイアウトを生成する(device),
        2 => 材質のセット::try_レイアウトを生成する(device, 表容量, 材質サンプラー),
        3 => 照明問い合わせのセット::try_レイアウトを生成する(device, 照明束縛),
        _ => 空のセット::try_レイアウトを生成する(device),
    }
}
