//! `--cloth-xpbd-reference-bending <曲げのコンプライアンス>`が受け取る布の曲げのコンプライアンス(毎ニュートンメートル)。
//! 0以上の有限値だけを受け取り、blitz_simの`曲げのコンプライアンス`へ写す。距離のコンプライアンス(メートル毎ニュートン)の指定と別の型にするのは、
//! 次元が違う2つの値が起動設定の中で取り違えられないようにするためである。

use super::argument_error::起動引数の解析Error;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(crate) struct 布の曲げのコンプライアンス指定(f32);

impl Default for 布の曲げのコンプライアンス指定 {
    /// `--cloth-xpbd-reference-bending`を指定しない参照比較の布が採る曲げのコンプライアンス。吊るし布のプリセットと同じ10毎ニュートンメートルである。
    fn default() -> Self {
        Self(10.0)
    }
}

impl 布の曲げのコンプライアンス指定 {
    pub(crate) fn try_from文字列(文字列: &str) -> Result<Self, 起動引数の解析Error> {
        let 値: f32 = 文字列.parse().map_err(|_| 起動引数の解析Error::布の曲げのコンプライアンス不正(format!("数として読めない({文字列})")))?;
        if !値.is_finite() || 値 < 0.0 {
            return Err(起動引数の解析Error::布の曲げのコンプライアンス不正(format!("0以上の有限値でない({値})")));
        }
        Ok(Self(値))
    }

    /// blitz_simの物性へ写す境界。
    pub(crate) fn 値(self) -> f32 {
        self.0
    }
}
