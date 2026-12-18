//! @explain 画像上の位置: ブラシの入力の点を、画像の画素で数えた位置。UV 展開図上の点からこの位置へ変換する計算は画面側が持つ。

use blitz_design::{MValueObject, M不変Data};

use super::画像上の位置の置き換えError;

/// @proof @explain 画像上の位置とは、画像の左上の角を原点とし、右向きを正とする横座標と下向きを正とする縦座標を、画像の画素で数えた有限の2成分の組のことである。画素(列 i, 行 j)の中心は (i + 0.5, j + 0.5) である。
/// 画像の外の位置も表す(ブラシの中心が画像の外にあっても、半径が画像にかかれば塗る)。横と縦は同じ種類の数なので、既定の値(原点)から `try_with横`・`try_with縦` で1つずつ置き換えて作る。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct 画像上の位置 {
    横: f32,
    縦: f32,
}

impl M不変Data for 画像上の位置 {}
impl MValueObject for 画像上の位置 {}

impl 画像上の位置 {
    /// @explain 横を置き換えた位置を返す。有限値でなければエラーを返す。
    pub fn try_with横(self, 横: f32) -> Result<Self, 画像上の位置の置き換えError> {
        if !横.is_finite() {
            return Err(画像上の位置の置き換えError::横が有限値でない { 横 });
        }
        Ok(Self { 横, ..self })
    }

    /// @explain 縦を置き換えた位置を返す。有限値でなければエラーを返す。
    pub fn try_with縦(self, 縦: f32) -> Result<Self, 画像上の位置の置き換えError> {
        if !縦.is_finite() {
            return Err(画像上の位置の置き換えError::縦が有限値でない { 縦 });
        }
        Ok(Self { 縦, ..self })
    }

    /// @explain 左から右へ増える、画素で数えた横の成分。
    pub fn 横(&self) -> f32 {
        self.横
    }

    /// @explain 上から下へ増える、画素で数えた縦の成分。
    pub fn 縦(&self) -> f32 {
        self.縦
    }
}
