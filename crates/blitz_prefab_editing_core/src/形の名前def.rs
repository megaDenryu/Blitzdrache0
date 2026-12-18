//! @proof @coupled @see 形の名前: 画面に出す名前の規則(空でない・64文字以下・制御文字を含まない)を満たす文字列。規則はモデル編集のコアの `利用者が付ける名前` が持つ。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断1・判断3。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{利用者が付ける名前, 利用者が付ける名前の生成Error};

/// @proof @contract 形の名前とは、形Mapの形に人が付ける名前のことである。空でなく、64文字以下で、制御文字を含まない。重複してよい。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 形の名前(利用者が付ける名前);

impl M不変Data for 形の名前 {}
impl MValueObject for 形の名前 {}

impl 形の名前 {
    /// @contract 文字列を確認して、形の名前を作る。空か、64文字を超えるか、制御文字を含むなら断る。
    pub fn try_from文字列(文字列: &str) -> Result<Self, 利用者が付ける名前の生成Error> {
        利用者が付ける名前::try_from文字列(文字列).map(Self)
    }

    pub fn 文字列(&self) -> &str {
        self.0.文字列()
    }

    // @purpose @contract 規則を満たすと分かっている定数の文字列から作る。新しいプレハブの既定の名前に使う。
    pub(crate) fn from規則を満たす定数(文字列: &'static str) -> Self {
        match Self::try_from文字列(文字列) {
            Ok(名前) => 名前,
            Err(理由) => panic!("既定の名前「{文字列}」は名前の規則を満たす(破れたのはバグである): {理由}"),
        }
    }
}
