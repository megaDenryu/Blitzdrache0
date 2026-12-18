//! @explain @contract @purpose `--cloth-xpbd-reference <コンプライアンス>`(と`--cloth-xpbd-reference-below-floor <コンプライアンス>`)が受け取る布のコンプライアンス(メートル毎ニュートン)。
//! 0以上の有限値だけを受け取り、blitz_simの`コンプライアンス`へ写す。裸の`f32`で運ばないのは、露出倍率やブレンド係数と同じ姿の値が
//! 起動設定の中で取り違えられないようにするためである。文字列からの解析は起動引数を読む側が持ち、この型は数の受理だけを持つ。

use thiserror::Error;

#[derive(Debug, Error)]
pub enum 布のコンプライアンス指定の生成Error {
    #[error("0以上の有限値でない({実測})")]
    範囲の外 { 実測: f32 },
}

/// @explain @contract 布のコンプライアンス(メートル毎ニュートン)。0以上の有限値だけを受け取る。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 布のコンプライアンス指定(f32);

impl 布のコンプライアンス指定 {
    /// @contract 0以上の有限値だけを受け取り、それ以外はエラーを返す。
    pub fn try_new(値: f32) -> Result<Self, 布のコンプライアンス指定の生成Error> {
        if !値.is_finite() || 値 < 0.0 {
            return Err(布のコンプライアンス指定の生成Error::範囲の外 { 実測: 値 });
        }
        Ok(Self(値))
    }

    /// @explain blitz_simの物性へ写す境界。
    pub fn 値(self) -> f32 {
        self.0
    }
}
