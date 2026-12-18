//! @proof @contract 建物の区画(種類4)の内容の中の建物1件を読めない理由。どの理由も、区画のチャンク座標と、区画の中の建物の番号(先頭が0)を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::建物の確認Error;

/// @proof 建物の区画のreadErrorとは、建物の区画の中の建物1件が、置ける建物の表に無い定義を指すか、識別子が UTF-8 でないか、値が配置の検査を通らない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 建物の区画のreadError {
    /// @contract 建物定義の識別子が、置ける建物の表に無い。
    #[error("チャンク({東西の番号}, {南北の番号})の{建物の番号}番目の建物は、置ける建物の表に無い未知の建物定義を指す")]
    未知の建物定義 {
        東西の番号: i32,
        南北の番号: i32,
        建物の番号: u32,
    },
    /// @contract 識別子か建物定義の識別子のバイト列が UTF-8 でない。
    #[error("チャンク({東西の番号}, {南北の番号})の{建物の番号}番目の建物の識別子が UTF-8 の文字列でない")]
    識別子が文字列でない {
        東西の番号: i32,
        南北の番号: i32,
        建物の番号: u32,
    },
    /// @contract 建物の値(位置・向き・半径・識別子の重複)が配置の検査を通らない。
    #[error("建物の区画の値が不正である: {0}")]
    値が不正(建物の確認Error),
}

impl M不変Data for 建物の区画のreadError {}
impl MValueObject for 建物の区画のreadError {}
