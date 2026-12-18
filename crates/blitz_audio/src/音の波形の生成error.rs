//! @explain 音の波形とその部品(標本化周波数・チャンネルの数)を作れなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

/// @explain 音の波形の生成Errorとは、標本化周波数・チャンネルの数・標本の列のどれかが音の波形の不変条件を破っていた失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 音の波形の生成Error {
    #[error("標本化周波数は{下限}以上{上限}以下でなければならない: {毎秒の標本の数}")]
    標本化周波数が範囲外 {
        毎秒の標本の数: u32,
        下限: u32,
        上限: u32,
    },
    #[error("チャンネルの数は1か2でなければならない: {数}")]
    チャンネルの数が1でも2でもない {
        数: u16,
    },
    #[error("音の波形の標本の列が空である")]
    標本が無い,
    #[error("標本の数{標本の数}がチャンネルの数{チャンネルの数}の倍数でない")]
    標本の数がチャンネルの数の倍数でない {
        標本の数: usize,
        チャンネルの数: u16,
    },
}

impl M不変Data for 音の波形の生成Error {}
impl MValueObject for 音の波形の生成Error {}
