//! @explain @contract @purpose `--cloth-xpbd-reference-bending <曲げのコンプライアンス>`が受け取る布の曲げのコンプライアンス(毎ニュートンメートル)。
//! 0以上の有限値だけを受け取り、blitz_simの`曲げのコンプライアンス`へ写す。距離のコンプライアンス(メートル毎ニュートン)の指定と別の型にするのは、
//! 次元が違う2つの値が起動設定の中で取り違えられないようにするためである。文字列からの解析は起動引数を読む側が持ち、この型は数の受理だけを持つ。

use thiserror::Error;

#[derive(Debug, Error)]
pub enum 布の曲げのコンプライアンス指定の生成Error {
    #[error("0以上の有限値でない({実測})")]
    範囲の外 { 実測: f32 },
}

/// @explain @contract 布の曲げのコンプライアンス(毎ニュートンメートル)。0以上の有限値だけを受け取る。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 布の曲げのコンプライアンス指定(f32);

impl Default for 布の曲げのコンプライアンス指定 {
    /// @explain @coupled `--cloth-xpbd-reference-bending`を指定しない参照比較の布が採る曲げのコンプライアンス。吊るし布のプリセットと同じ10毎ニュートンメートルである。
    fn default() -> Self {
        Self(10.0)
    }
}

impl 布の曲げのコンプライアンス指定 {
    /// @contract 0以上の有限値だけを受け取り、それ以外はエラーを返す。
    pub fn try_new(値: f32) -> Result<Self, 布の曲げのコンプライアンス指定の生成Error> {
        if !値.is_finite() || 値 < 0.0 {
            return Err(布の曲げのコンプライアンス指定の生成Error::範囲の外 { 実測: 値 });
        }
        Ok(Self(値))
    }

    /// @explain blitz_simの物性へ写す境界。
    pub fn 値(self) -> f32 {
        self.0
    }
}
