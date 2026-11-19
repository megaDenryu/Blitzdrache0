//! UIテクスチャ台帳のディスクリプタ資源と一部の書き換えの書き込み元を生成する。どちらかで失敗したら、先に作った方を捨ててからエラーを返す。

use std::collections::HashMap;

use super::UIテクスチャレジストリ;
use super::uiテクスチャの破棄待ちdef::UIテクスチャの破棄待ち;
use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::ui::descriptor::UIテクスチャのディスクリプタ資源;
use crate::vulkan::ui::部分の書き換え::一部の書き換えの書き込み元;

impl UIテクスチャレジストリ {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let ディスクリプタ資源 = UIテクスチャのディスクリプタ資源::try_確保する(確保係)?;
        let 書き込み元 = match 一部の書き換えの書き込み元::try_確保する(確保係) {
            Ok(書き込み元) => 書き込み元,
            Err(誤り) => {
                ディスクリプタ資源.破棄する(device);
                return Err(誤り);
            }
        };
        Ok(Self {
            ディスクリプタ資源,
            表: HashMap::new(),
            破棄待ち: UIテクスチャの破棄待ち::empty(),
            書き込み元,
        })
    }
}
