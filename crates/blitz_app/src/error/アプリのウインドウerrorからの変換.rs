//! アプリのウインドウの失敗を既存の起動エラーへ写し、利用者に出る失敗の文言を保つ。

use super::起動Error;
use blitz_display::アプリのウインドウdef::アプリのウインドウError;

impl From<アプリのウインドウError> for 起動Error {
    fn from(誤り: アプリのウインドウError) -> Self {
        match 誤り {
            アプリのウインドウError::ウィンドウ生成失敗(誤り) => Self::ウインドウ生成失敗(誤り),
            アプリのウインドウError::レンダラー失敗(誤り) => Self::レンダラー失敗(誤り),
            アプリのウインドウError::埋め込みシェーダーの組み立て失敗(誤り) => 誤り.into(),
            アプリのウインドウError::UIテクスチャ素材不正(誤り) => Self::UIテクスチャ素材不正(誤り),
        }
    }
}
