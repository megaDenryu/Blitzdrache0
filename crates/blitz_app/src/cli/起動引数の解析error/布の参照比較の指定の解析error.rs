//! @explain 布の参照比較の指定の引数の解析で返す型付きエラー。
//! `布のコンプライアンス不正`は、`--cloth-xpbd-reference`と`--cloth-xpbd-reference-below-floor`のどちらだったかを中身が名指しする。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 布の参照比較の指定の解析Error {
    #[error("--cloth-xpbd-reference系の引数(コンプライアンス)が不正だった: {0}")]
    布のコンプライアンス不正(String),
    #[error("--cloth-xpbd-reference-bending引数が不正だった: {0}")]
    布の曲げのコンプライアンス不正(String),
    #[error("--cloth-xpbd-reference-shape引数が不正だった: {0}")]
    参照比較の題材の形不正(String),
}
