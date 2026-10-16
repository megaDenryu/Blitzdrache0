//! 散布除外バッファ: 道路の中心線から、植生の散布を避ける距離。切土盛土のなじみ距離にも使う。
//! 参照: `_doc/計画/ユビキタス言語/エディター/ゲーム開発用エディター/確定した語.md`「チャンクの道路」。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, 大域メートル};

/// 散布除外バッファとは、道路の中心線からどれだけの距離まで植生の散布を避けるかを表す、0以上の有限の長さのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 散布除外バッファ(メートル);

impl M不変Data for 散布除外バッファ {}
impl MValueObject for 散布除外バッファ {}

impl 散布除外バッファ {
    /// 長さが0以上の有限値であることを確かめて作る。
    pub fn try_new(長さ: メートル) -> Result<Self, 散布除外バッファの生成Error> {
        if !長さ.値().is_finite() || 長さ.値() < 0.0 {
            return Err(散布除外バッファの生成Error::零以上の有限値でない { 長さ });
        }
        Ok(Self(長さ))
    }

    /// バッファの長さ。
    pub fn 長さ(&self) -> メートル {
        self.0
    }

    // バッファの長さを倍精度で求める。
    pub(crate) fn 倍精度の長さ(&self) -> 大域メートル {
        大域メートル::fromメートル(self.0)
    }
}

/// 散布除外バッファの失敗とは、渡した長さが散布除外バッファとして使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 散布除外バッファの生成Error {
    /// 長さが負か有限でない。
    #[error("散布除外バッファ{長さ:?}が0以上の有限値でない")]
    零以上の有限値でない {
        /// 渡した長さ。
        長さ: メートル,
    },
}

impl M不変Data for 散布除外バッファの生成Error {}
impl MValueObject for 散布除外バッファの生成Error {}
