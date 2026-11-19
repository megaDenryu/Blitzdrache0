//! コマンドの仮の適用Error: コマンドを仮に当てた層の結果を作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{モデルのコマンドの確認Error, 層の識別子};

/// コマンドの仮の適用Errorとは、ファイルを変えずにコマンドを仮に当てて層の結果を作るときの、失敗の理由のことである。コマンドの確認に落ちたか、当てた後に指定した層が無いかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum コマンドの仮の適用Error {
    /// コマンドの確認に落ちた。
    #[error("コマンドを仮に当てられない: {0}")]
    確認に落ちた(#[from] モデルのコマンドの確認Error),
    /// コマンドを当てた後の積み重ねに、指定した層が無い。
    #[error("コマンドを当てた後に、層{}は無い", .層.番号())]
    当てた後にその層が無い {
        /// 結果を読もうとした層の識別子。
        層: 層の識別子,
    },
}

impl M不変Data for コマンドの仮の適用Error {}
impl MValueObject for コマンドの仮の適用Error {}
