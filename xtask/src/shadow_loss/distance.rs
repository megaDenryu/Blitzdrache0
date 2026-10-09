//! 候補として与える距離。担当するのは、文字列の検証と、文字列と数の両方の保持である。
//!
//! 文字列を捨てないのは、値をどう解釈するかの正本を`blitz_app`側へ置いたままにするためであり、
//! 数を持つのは、負の対照の判定がその距離の切る場所を世界の幾何と突き合わせるためである。

use super::argument_error::影の欠落計器の引数の読み取りError;

pub(super) struct 距離メートル {
    文字列: String,
    値: f64,
}

impl 距離メートル {
    /// 0以下と非有限を拒むのは、どちらも「影を落とす個体が1体も無い」か「比較が常に偽になる」のどちらかになり、
    /// 距離の水準として意味を持たないためである。
    pub(super) fn try_new(文字列: &str) -> Result<Self, 影の欠落計器の引数の読み取りError> {
        let 値 = 文字列.parse::<f64>().map_err(|誤り| 影の欠落計器の引数の読み取りError::距離を数として読めない { 文字列: 文字列.to_string(), 誤り })?;
        if !値.is_finite() || 値 <= 0.0 {
            return Err(影の欠落計器の引数の読み取りError::距離が正の有限値でない { 文字列: 文字列.to_string() });
        }
        Ok(Self { 文字列: 文字列.to_string(), 値 })
    }

    pub(super) fn 文字列(&self) -> &str {
        &self.文字列
    }

    pub(super) fn 値(&self) -> f64 {
        self.値
    }
}
