//! @purpose @see 画像を塗る位置: UV のパネルが、画像を塗る操作(`画像を塗る操作`)に添えて層6へ渡す、下地の画像上の位置。
//! 層4はコアの画像の型を知らないため、コアの `画像上の位置` と別の型にし、層6がコアの型へ写す。図の点から画像の画素の位置へ写す計算は UV のパネル(層5)が持つ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断9・判断10と、節「U9-0」。

use blitz_design::{MValueObject, M不変Data};

use crate::画像を塗る位置の置き換えerror::画像を塗る位置の置き換えError;

/// @explain @contract 画像を塗る位置とは、下地の画像の左上の角を原点とし、右向きを正とする横座標と下向きを正とする縦座標を、画像の画素で数えた有限の2成分の組のことである。画像の外の位置も表す。横と縦は同じ種類の数なので、既定の値(原点)から `try_with横`・`try_with縦` で1つずつ置き換えて作る。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct 画像を塗る位置 {
    横: f32,
    縦: f32,
}

impl M不変Data for 画像を塗る位置 {}
impl MValueObject for 画像を塗る位置 {}

impl 画像を塗る位置 {
    /// @explain 横を置き換えた位置を返す。有限値でなければエラーを返す。
    pub fn try_with横(self, 横: f32) -> Result<Self, 画像を塗る位置の置き換えError> {
        if !横.is_finite() {
            return Err(画像を塗る位置の置き換えError::横が有限値でない { 横 });
        }
        Ok(Self { 横, ..self })
    }

    /// @explain 縦を置き換えた位置を返す。有限値でなければエラーを返す。
    pub fn try_with縦(self, 縦: f32) -> Result<Self, 画像を塗る位置の置き換えError> {
        if !縦.is_finite() {
            return Err(画像を塗る位置の置き換えError::縦が有限値でない { 縦 });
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
