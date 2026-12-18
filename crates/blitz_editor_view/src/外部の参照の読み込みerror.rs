//! @explain glTF の外部の参照を、選んだファイルのフォルダーから読めなかった理由。

use blitz_editor_core::名前の生成Error;

const 参照の置き場所の案内: &str = "選んだファイルのフォルダーとその下だけを読みます。参照のファイルを同じフォルダーかその下に置いて書き出し直してください。";

#[derive(Debug, thiserror::Error)]
pub enum 外部の参照の読み込みError {
    #[error("参照の表記が相対パスの規則に合いません（{0}）。{案内}", 案内 = 参照の置き場所の案内)]
    相対パスの表記(#[from] 名前の生成Error),
    /// @explain 参照先が選んだファイルのフォルダーの外にある。
    #[error("{案内}", 案内 = 参照の置き場所の案内)]
    フォルダーの外,
    #[error(transparent)]
    読めない(#[from] std::io::Error),
}
