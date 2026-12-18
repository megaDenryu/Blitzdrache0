//! @explain 画像の区画の生成Error: 渡した寸法と画素の列で、画像の区画を作れない理由。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 画像の区画の生成Error {
    #[error("区画の寸法{幅}×{高さ}画素は、区画の一辺{一辺}画素を超える")]
    寸法が区画の一辺を超える {
        幅: u16,
        高さ: u16,
        一辺: u16,
    },
    #[error("区画の画素は{期待するバイト数}バイトであるはずが、{渡したバイト数}バイトだった")]
    画素のバイト数が寸法に合わない {
        期待するバイト数: usize,
        渡したバイト数: usize,
    },
}

impl M不変Data for 画像の区画の生成Error {}
impl MValueObject for 画像の区画の生成Error {}
