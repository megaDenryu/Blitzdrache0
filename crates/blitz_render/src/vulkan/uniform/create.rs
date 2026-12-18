//! @explain @contract フレームシェーダー定数バッファ3本の生成局面。呼ばれるのはレンダラー生成時の1回だけであり、
//! 以降のフレームは書き込みと参照しかしない。途中で失敗したら、それまでに確保した器をその場で逆順に破棄する。
//! 部分的に生成された資源は呼び出し元から見えない。

use super::定数バッファdef::定数バッファ;
use super::{ビュー定数のバイト列, フレームシェーダー定数, 多段影定数のバイト列, 空パス定数のバイト列};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;

impl フレームシェーダー定数 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let ビュー = 定数バッファ::try_new(確保係, ビュー定数のバイト列::バイト長)?;
        let 多段影 = match 定数バッファ::try_new(確保係, 多段影定数のバイト列::バイト長) {
            Ok(値) => 値,
            Err(エラー) => {
                ビュー.破棄する(device);
                return Err(エラー);
            }
        };
        let 空パス = match 定数バッファ::try_new(確保係, 空パス定数のバイト列::バイト長) {
            Ok(値) => 値,
            Err(エラー) => {
                多段影.破棄する(device);
                ビュー.破棄する(device);
                return Err(エラー);
            }
        };
        Ok(Self { ビュー, 多段影, 空パス })
    }
}
