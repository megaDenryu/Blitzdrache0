//! @explain 保存単位を採れない場合と、読み込み全体を続けられない場合を区別する。外へ返す読み込み結果では、読み込み元の入出力の失敗と、容れ物を読めなかった理由を分けて返す。

use std::collections::TryReserveError;
use std::convert::Infallible;

use crate::容れ物のreadError;

pub(super) enum 保存単位のreadError<入出力> {
    内容破損,
    メモリを確保できない,
    入出力(入出力),
}

impl<入出力> From<TryReserveError> for 保存単位のreadError<入出力> {
    fn from(_: TryReserveError) -> Self {
        Self::メモリを確保できない
    }
}

impl<入出力> 保存単位のreadError<入出力> {
    pub(super) fn check読み続けられる失敗(self) -> Result<(), 読み込み元の入出力を含む容れ物のreadError<入出力>> {
        match self {
            Self::内容破損 => Ok(()),
            Self::メモリを確保できない => Err(読み込み元の入出力を含む容れ物のreadError::容れ物を読めない(容れ物のreadError::メモリを確保できない)),
            Self::入出力(理由) => Err(読み込み元の入出力を含む容れ物のreadError::入出力(理由)),
        }
    }
}

impl<入出力> 保存単位のreadError<入出力> {
    // @explain 最後の保存単位だけを読む経路で、保存単位を読めなかった失敗を読み込み全体の失敗にする。候補を前へ戻って探さないので、内容の破損は採れる保存単位が無いことになる。
    pub(super) fn into読み込み全体の失敗(self) -> 読み込み元の入出力を含む容れ物のreadError<入出力> {
        match self.check読み続けられる失敗() {
            Err(失敗) => 失敗,
            Ok(()) => 読み込み元の入出力を含む容れ物のreadError::容れ物を読めない(容れ物のreadError::採れる保存単位が無い),
        }
    }
}

pub(super) enum 読み込み元の入出力を含む容れ物のreadError<入出力> {
    容れ物を読めない(容れ物のreadError),
    入出力(入出力),
}

impl<入出力> 読み込み元の入出力を含む容れ物のreadError<入出力> {
    pub(super) fn try_into容れ物のread_error(self) -> Result<容れ物のreadError, 入出力> {
        match self {
            Self::容れ物を読めない(理由) => Ok(理由),
            Self::入出力(理由) => Err(理由),
        }
    }
}

impl 読み込み元の入出力を含む容れ物のreadError<Infallible> {
    pub(super) fn into容れ物のread_error(self) -> 容れ物のreadError {
        match self.try_into容れ物のread_error() {
            Ok(理由) => 理由,
            Err(起きない失敗) => match 起きない失敗 {},
        }
    }
}
