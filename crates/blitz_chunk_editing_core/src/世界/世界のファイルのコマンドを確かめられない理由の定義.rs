//! 世界のファイルのコマンドを今のファイルへ適用できない理由。選択肢は世界のファイルのコマンドと1対1に対応する。

use blitz_design::{MValueObject, M不変Data};

use crate::地表材質::材質のコマンドを確かめられない理由;
use crate::見下ろし図::見下ろし図のコマンドを確かめられない理由;
use crate::造成を確かめられない理由;
use crate::道路::道路のコマンドを確かめられない理由;
use crate::{建物を確かめられない理由, 散布を確かめられない理由};

/// 世界のファイルのコマンドを確かめられない理由とは、世界のファイルのコマンドを今のファイルへ適用できない理由を、資源ごとの選択肢で表したもののことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 世界のファイルのコマンドの確認Error {
    /// 造成のコマンドを適用できない。
    #[error(transparent)]
    造成(#[from] 造成を確かめられない理由),
    /// 材質のコマンドを適用できない。
    #[error(transparent)]
    材質(#[from] 材質のコマンドを確かめられない理由),
    /// 建物のコマンドを適用できない。
    #[error(transparent)]
    建物(#[from] 建物を確かめられない理由),
    /// 散布のコマンドを適用できない。
    #[error(transparent)]
    散布(#[from] 散布を確かめられない理由),
    /// 道路のコマンドを適用できない。
    #[error(transparent)]
    道路(#[from] 道路のコマンドを確かめられない理由),
    /// 見下ろし図のコマンドを適用できない。
    #[error(transparent)]
    見下ろし図(#[from] 見下ろし図のコマンドを確かめられない理由),
}

impl M不変Data for 世界のファイルのコマンドの確認Error {}
impl MValueObject for 世界のファイルのコマンドの確認Error {}
