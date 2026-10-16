//! 共有資源を順に確保する局面。呼ばれるのはレンダラー生成時の1度だけである。
//! 途中で失敗したら、そこまでに確保した資源をその場で逆順に破棄するため、部分的に生成された組は呼び出し元から見えない。
//!
//! 材質テクスチャ表の容量と照明の束縛レイアウトを受け取るのは、どちらもセットレイアウトの一部だからである。
//! 表の要素数はディスクリプタ配列の要素数であり、照明の束縛レイアウトは照明問い合わせのセットが宣言するバインドの並びを決める。

use ash::vk;

use super::共有資源;
use crate::error::レンダラーError;
use crate::vulkan;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::シーンセットレイアウト;
use crate::vulkan::パイプライン台帳::照明束縛レイアウト;
use crate::vulkan::材質資源表::テクスチャ表レイアウト容量;
use crate::vulkan::点光源の影の立方体配列::点光源の影の立方体配列;

impl 共有資源 {
    pub(in crate::renderer::generate) fn try_new(
        確保係: &GPU資源の確保係<'_>, queue: vk::Queue, queue_family_index: u32, 表容量: テクスチャ表レイアウト容量, 照明束縛: 照明束縛レイアウト
    ) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 点光源の影 = 点光源の影の立方体配列::try_new(確保係)?;
        let 転送 = match vulkan::transfer::転送実行環境::try_new(device, queue, queue_family_index) {
            Ok(値) => 値,
            Err(誤り) => {
                点光源の影.破棄する(device);
                return Err(誤り);
            }
        };
        // 立方体配列を生成直後に深度読み取りのレイアウトへ移す。影を落とす灯を1件も持たない世界はこの画像へ
        // 1本もパスを積まず、レンダーグラフがバリアを1つも出さないためである(未定義のレイアウトのまま束縛される)。
        if let Err(誤り) = 点光源の影.try_初期レイアウトを深度読み取りへ整える(&転送) {
            転送.破棄する();
            点光源の影.破棄する(device);
            return Err(誤り);
        }
        match シーンセットレイアウト::try_new(確保係, 表容量, 照明束縛) {
            Ok(セットレイアウト) => Ok(Self {
                点光源の影, 転送, セットレイアウト
            }),
            Err(誤り) => {
                転送.破棄する();
                点光源の影.破棄する(device);
                Err(誤り)
            }
        }
    }
}
