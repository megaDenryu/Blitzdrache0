//! @explain チャンク目録への登録と中身の追加で返す型付きエラー。

use crate::チャンク座標;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum チャンク目録の登録Error {
    #[error("チャンク目録に座標(x={}, z={})が二重に登録された", .0.x(), .0.z())]
    座標重複(チャンク座標),
    #[error("チャンク目録に地形の項目が無い座標(x={}, z={})へ、中身は入れられない", .0.x(), .0.z())]
    地形の無い座標への中身(チャンク座標),
}
