//! @purpose @explain 沈めた遠景の面と詳細面の隙間の集計。最小の隙間と、隙間が正でなかった標本の数を持つ。
//!
//! 正でない隙間は遠景の面が詳細面を突き抜けたことを意味する。突き抜けたまま焼くと、近景と遠景が入れ替わる距離で
//! 地面が抜けて見える。数えた結果を失敗へ変える規則もこの型が持ち、集計と判定が離れないようにする。

use blitz_math::メートル;

use super::error::遠景のコンパイルError;

pub(super) struct 隙間の集計 {
    最小隙間: Option<メートル>,
    正でない隙間数: usize,
}

impl 隙間の集計 {
    /// @contract 標本を1つも数えていない集計。標本を数えるまで最小隙間は無い。
    pub(super) fn empty() -> Self {
        Self { 最小隙間: None, 正でない隙間数: 0 }
    }

    /// @contract @see 非数の隙間は最小の候補にしない。非数の隙間は0以下の判定も偽になるため、集計の失敗にも数えない(説明書 1.2)。
    fn 最小隙間を更新する(&mut self, 隙間: メートル) {
        if 隙間.値().is_nan() {
            return;
        }
        self.最小隙間 = match self.最小隙間 {
            Some(最小) if 最小 <= 隙間 => Some(最小),
            Some(_) | None => Some(隙間),
        };
    }

    pub(super) fn 隙間を1つ数える(&mut self, 隙間: メートル) {
        self.最小隙間を更新する(隙間);
        if 隙間 <= メートル::new(0.0) {
            self.正でない隙間数 += 1;
        }
    }

    /// @proof セル1つ分の集計を取り込む。最小どうしの最小は全標本の最小に等しいため、セルごとに畳んでも結果は変わらない。
    pub(super) fn 別の集計を取り込む(&mut self, 他: &Self) {
        if let Some(他の最小隙間) = 他.最小隙間 {
            self.最小隙間を更新する(他の最小隙間);
        }
        self.正でない隙間数 += 他.正でない隙間数;
    }

    /// @contract 非数でない隙間を1つも数えていなければ None。
    pub(super) fn 最小隙間(&self) -> Option<メートル> {
        self.最小隙間
    }

    pub(super) fn 正でない隙間数(&self) -> usize {
        self.正でない隙間数
    }

    pub(super) fn try_正でない隙間があれば失敗にする(&self) -> Result<(), 遠景のコンパイルError> {
        if self.正でない隙間数 == 0 {
            Ok(())
        } else {
            Err(遠景のコンパイルError::正でない隙間(self.正でない隙間数))
        }
    }
}
