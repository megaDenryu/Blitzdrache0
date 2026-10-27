//! 要求の受け手のプロジェクト置き場を替えられない理由。開いている編集ファイルの保存先と、返事に書く置き場からの相対パスが、替える前の置き場を指したままになるのを防ぐ。

use blitz_design::{MValueObject, M不変Data};

/// プロジェクト置き場の書き換えErrorとは、要求の受け手のプロジェクト置き場を替えられない理由のことである。この失敗を返したとき、置き場は替わっていない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum プロジェクト置き場の書き換えError {
    /// Web の道具の編集ファイルを1つ以上開いている。
    #[error("Web の道具の編集ファイルを {開いている数} 個開いているため、プロジェクト置き場を替えられない")]
    編集ファイルを開いている {
        /// 開いている編集ファイルの数。
        開いている数: usize,
    },
}

impl M不変Data for プロジェクト置き場の書き換えError {}
impl MValueObject for プロジェクト置き場の書き換えError {}
