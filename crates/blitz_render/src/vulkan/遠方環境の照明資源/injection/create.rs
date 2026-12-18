//! @explain @contract 解析入力の注入資源の生成局面。呼ばれるのは検収が注入処理を呼び出した1回だけであり、以降のフレームは
//! 出来上がったバッファを転送元に取るだけである。途中で失敗したら、それまでに確保したバッファを逆順に破棄する。

use super::注入元バッファdef::注入元バッファ;
use super::{bytes, 解析入力の注入資源};
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::派生表現の資源::派生表現の資源;
use crate::遠方環境::遠方環境の解析入力;
use crate::間接照明::間接照明Error;

impl 解析入力の注入資源 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, 派生表現: &派生表現の資源, 入力: &遠方環境の解析入力) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        入力.try_粗さ段数と噛み合うか(派生表現.鏡面畳込みの解像度().粗さ段数()).map_err(|エラー| レンダラーError::from(間接照明Error::from(エラー)))?;
        let 拡散照度 = 注入元バッファ::try_new(確保係, &bytes::拡散照度のバイト列(入力, 派生表現.拡散照度の解像度()))?;
        let 鏡面畳込み = match 注入元バッファ::try_new(確保係, &bytes::鏡面畳込みのバイト列(入力, 派生表現.鏡面畳込みの解像度())) {
            Ok(バッファ) => バッファ,
            Err(エラー) => {
                拡散照度.破棄する(device);
                return Err(エラー);
            }
        };
        match 注入元バッファ::try_new(確保係, &bytes::反射率積分表のバイト列(入力.反射率積分表(), 派生表現.反射率積分表の解像度())) {
            Ok(反射率積分表) => Ok(Self {
                拡散照度, 鏡面畳込み, 反射率積分表
            }),
            Err(エラー) => {
                鏡面畳込み.破棄する(device);
                拡散照度.破棄する(device);
                Err(エラー)
            }
        }
    }
}
