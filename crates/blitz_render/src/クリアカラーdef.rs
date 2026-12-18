//! @explain 描画のクリアカラーを表す値オブジェクト。

use thiserror::Error;

/// @explain @purpose クリアカラーの成分が正規化範囲(0.0〜1.0)を外れたときのエラー。
/// クリアカラー専用の軽量エラーであり、レンダラーエラーとは独立に扱う
/// （生成する 段階ではレンダラーがまだ存在しないため）。
#[derive(Debug, Error, Clone, Copy, PartialEq)]
#[error("クリアカラーの成分が0.0から1.0の範囲外だった: {0}")]
pub struct クリアカラーの生成Error(pub f32);

/// @explain @contract フレーム先頭でカラーアタッチメントをクリアする色。rgba各成分は0.0〜1.0。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct クリアカラー {
    赤: f32,
    緑: f32,
    青: f32,
    不透明度: f32,
}

impl クリアカラー {
    /// @explain @purpose 赤・緑・青・不透明度がすべて0の色。覆いの割合を掛けた色で持つ画像を、何も覆っていない画素の値で消去するときに使う。
    pub(crate) const 透明な黒: Self = Self {
        赤: 0.0, 緑: 0.0, 青: 0.0, 不透明度: 0.0
    };

    /// @explain @contract 各成分が0.0〜1.0であることを検証して生成する。
    pub fn try_new(赤: f32, 緑: f32, 青: f32, 不透明度: f32) -> Result<Self, クリアカラーの生成Error> {
        for 成分 in [赤, 緑, 青, 不透明度] {
            if !(0.0..=1.0).contains(&成分) {
                return Err(クリアカラーの生成Error(成分));
            }
        }
        Ok(Self { 赤, 緑, 青, 不透明度 })
    }

    /// @explain @external GPU境界向けの変換: VulkanのRGBA配列表現に変換する。
    pub(crate) fn rgba配列(&self) -> [f32; 4] {
        [self.赤, self.緑, self.青, self.不透明度]
    }
}
