//! シーンの取り込みError: glTF のシーンを取り込めなかった理由。層の境目で、各段階の失敗を1つにまとめる。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::利用者が付ける名前の生成Error;

use crate::{シーンの木のreadError, メッシュのreadError, 取り込むglTFのparseError, 外部の参照の解決Error, 材質のreadError};

/// シーンの取り込みErrorとは、glTF のシーンを中間の形にできなかった理由のことである。F2 は、文をそのまま利用者へ出す。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum シーンの取り込みError {
    /// ファイルを読めない。
    #[error(transparent)]
    ファイル(#[from] 取り込むglTFのparseError),
    /// シーンのノードの木を読めない。
    #[error(transparent)]
    ノードの木(#[from] シーンの木のreadError),
    /// buffer か画像の中身を取れない。
    #[error(transparent)]
    参照(#[from] 外部の参照の解決Error),
    /// メッシュを読めない。
    #[error(transparent)]
    メッシュ(#[from] メッシュのreadError),
    /// 材質を読めない。
    #[error(transparent)]
    材質(#[from] 材質のreadError),
    /// 名前を名前の規則に合わせて作れない。
    #[error("名前を作れない: {0}")]
    名前(#[from] 利用者が付ける名前の生成Error),
}

impl M不変Data for シーンの取り込みError {}
impl MValueObject for シーンの取り込みError {}
