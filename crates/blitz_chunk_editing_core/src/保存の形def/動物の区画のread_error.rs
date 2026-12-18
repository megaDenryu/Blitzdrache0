//! @explain 動物の区画のreadError: 動物の区画(種類8)の内容の中の動物1匹を読めない理由。区画の中の動物の番号(先頭が0)を持つ理由と、動物List全体の検査の理由がある。

use blitz_design::{MValueObject, M不変Data};

use crate::動物の確認Error;

/// @proof 動物の区画のreadErrorとは、動物の区画の中の動物が、置ける動物の表に無い定義を指すか、識別子か名前が UTF-8 でないか、値が配置の検査を通らない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 動物の区画のreadError {
    /// @explain 動物定義の識別子が、置ける動物の表に無い。
    #[error("動物の区画の{動物の番号}番目の動物は、置ける動物の表に無い未知の動物定義を指す")]
    未知の動物定義 {
        動物の番号: u32,
    },
    /// @contract 識別子・動物定義の識別子・名前のバイト列が UTF-8 でない。
    #[error("動物の区画の{動物の番号}番目の動物の識別子か名前が UTF-8 の文字列でない")]
    識別子か名前が文字列でない {
        動物の番号: u32,
    },
    /// @explain 動物の値(識別子・位置・回転・大きさ・名前・識別子の重複)が配置の検査を通らない。
    #[error("動物の区画の値が不正である: {0}")]
    値が不正(動物の確認Error),
}

impl M不変Data for 動物の区画のreadError {}
impl MValueObject for 動物の区画のreadError {}
