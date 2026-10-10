//! 表示の据え付けの失敗を既存の起動エラーへ写し、利用者に出る失敗の文言を保つ。

use super::起動Error;
use blitz_display::表示の据え付けdef::表示の据え付けError;

impl From<表示の据え付けError> for 起動Error {
    fn from(誤り: 表示の据え付けError) -> Self {
        match 誤り {
            表示の据え付けError::ウィンドウ生成失敗(誤り) => Self::ウィンドウ生成失敗(誤り),
            表示の据え付けError::レンダラー失敗(誤り) => Self::レンダラー失敗(誤り),
            表示の据え付けError::埋め込みシェーダーの組み立て失敗(誤り) => 誤り.into(),
            表示の据え付けError::UIテクスチャ素材不正(誤り) => Self::UIテクスチャ素材不正(誤り),
        }
    }
}
