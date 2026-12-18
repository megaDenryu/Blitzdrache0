// @explain @contract @see アニメーションクリップの目次素データ: 先頭データの JSON のアニメーションクリップ1つの項目(識別子と、そのアニメーションクリップの塊の識別子)。キーフレームは先頭データに書かず、塊に書く。
// 参照: `_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B9。

use blitz_editor_core::{塊の識別子, 識別子の付いた塊};
use serde::{Deserialize, Serialize};

use crate::アニメーションクリップの識別子;

#[derive(Serialize, Deserialize)]
pub(super) struct アニメーションクリップの目次素データ {
    識別子: u32,
    塊: u64,
}

impl アニメーションクリップの目次素データ {
    pub(super) fn fromアニメーションクリップと塊(アニメーションクリップ: アニメーションクリップの識別子, 塊: &識別子の付いた塊) -> Self {
        Self {
            識別子: アニメーションクリップ.番号(),
            塊: 塊.識別子().番号(),
        }
    }

    pub(super) fn toアニメーションクリップ(&self) -> アニメーションクリップの識別子 {
        アニメーションクリップの識別子::from番号(self.識別子)
    }

    pub(super) fn to塊の識別子(&self) -> 塊の識別子 {
        塊の識別子::from番号(self.塊)
    }
}
