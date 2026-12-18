//! @explain 外部の参照: glTF が、BIN の塊でも data: の URI でもなく、別のファイルとして指す buffer か画像。

use blitz_design::{MValueObject, M不変Data};

/// @explain 外部の参照とは、glTF で buffer か画像の中身として別のファイルを指す参照のことであり、glTF に書かれた URI と、URI の `%` の符号化を戻した相対パスの表記の組である。
/// 呼び出し側は、選んだファイルのフォルダーから相対パスの表記でファイルを読み、書かれた URI からバイト列への表にして渡す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 外部の参照 {
    参照の表記: String,
    相対パスの表記: String,
}

impl M不変Data for 外部の参照 {}
impl MValueObject for 外部の参照 {}

impl 外部の参照 {
    pub(crate) fn from参照の表記と相対パスの表記(参照の表記: String, 相対パスの表記: String) -> Self {
        Self { 参照の表記, 相対パスの表記 }
    }

    /// @explain glTF に書かれた URI。参照の中身の表の鍵に使う。
    pub fn 参照の表記(&self) -> &str {
        &self.参照の表記
    }

    /// @explain URI の `%` の符号化を戻した相対パスの表記。
    pub fn 相対パスの表記(&self) -> &str {
        &self.相対パスの表記
    }
}
