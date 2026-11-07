//! 保存の内容をタイムラインのファイルとして読めない理由。

use blitz_design::{MValueObject, M不変Data};

use super::タイムラインの検証errordef::タイムラインの検証Error;

/// タイムラインの読み込みErrorとは、保存の内容をタイムラインのファイルとして読めない理由のことである。JSON として読めない・読めない版・検証に落ちたの3つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum タイムラインの読み込みError {
    /// JSON として読めない。UTF-8 でない保存の内容と、保存の形の欄に合わない保存の内容を含む。
    #[error("JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// 版が、読める版でない。
    #[error("タイムラインの版{版}は読めない(読める版は{読める版})")]
    読めない版 {
        /// 保存の内容に書かれていた版。
        版: u32,
        /// このクレートが読める版。
        読める版: u32,
    },
    /// JSON として読めたが、タイムラインの不変条件を満たさない。
    #[error("タイムラインの検証に落ちた: {0}")]
    検証に落ちた(#[from] タイムラインの検証Error),
}

impl M不変Data for タイムラインの読み込みError {}
impl MValueObject for タイムラインの読み込みError {}
