//! @explain @purpose アプリのウインドウの失敗を既存の起動エラーへ変換し、利用者に出る失敗の文言を保つ。

use super::起動Error;
use blitz_display::アプリのウインドウdef::アプリのウインドウError;

impl From<アプリのウインドウError> for 起動Error {
    fn from(エラー: アプリのウインドウError) -> Self {
        match エラー {
            アプリのウインドウError::ウインドウ生成失敗(エラー) => Self::ウインドウ生成失敗(エラー),
            アプリのウインドウError::レンダラー失敗(エラー) => Self::レンダラー失敗(エラー),
            アプリのウインドウError::埋め込みシェーダーの組み立て失敗(エラー) => エラー.into(),
            アプリのウインドウError::UIテクスチャの更新の生成失敗(エラー) => Self::UIテクスチャの更新の生成失敗(エラー),
        }
    }
}
