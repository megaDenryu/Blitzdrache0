//! アニメーションチャンネル: 昇順の時刻列とそれに対応する値列を補間種別つきで持つ。

use blitz_math::秒;

use super::キーフレームのチャンネルの生成errordef::チャンネルの生成Error;
use super::補間方式::補間Kind;

/// `時刻列`と`値列`は同じ長さで、`時刻列`は昇順(glTFのサンプラー入力の規約)。
/// 構築後は値が変わらない。時刻列の全時刻は有限である。
#[derive(Debug, Clone, PartialEq)]
pub struct チャンネル<値> {
    時刻列: Vec<秒>,
    値列: Vec<値>,
    補間: 補間Kind,
}

impl<値> チャンネル<値> {
    /// 時刻列に非有限の時刻があれば拒む。
    pub fn try_new(時刻列: Vec<秒>, 値列: Vec<値>, 補間: 補間Kind) -> Result<Self, チャンネルの生成Error> {
        if let Some(添字) = 時刻列.iter().position(|時刻| !時刻.値().is_finite()) {
            return Err(チャンネルの生成Error::時刻が非有限 { 添字 });
        }
        Ok(Self { 時刻列, 値列, 補間 })
    }

    pub fn 時刻列(&self) -> &[秒] {
        &self.時刻列
    }

    pub fn 値列(&self) -> &[値] {
        &self.値列
    }

    pub fn 補間(&self) -> 補間Kind {
        self.補間
    }
}
