//! DLLの組み直しをまたいでも、番号のずれを起こさず選択肢を指す名前。

use crate::再生の選択肢の名前の生成errordef::再生の選択肢の名前の生成Error;

/// 再生の選択肢を指す、空でない所有する名前。現行のゲームにあるかはゲーム側で確かめる。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 再生の選択肢の名前 {
    名前: String,
}

impl blitz_design::M不変Data for 再生の選択肢の名前 {}
impl blitz_design::MValueObject for 再生の選択肢の名前 {}

impl 再生の選択肢の名前 {
    /// 所有する文字列から名前を作る。空の文字列は断り、DLLの中の文字列は借りない。
    pub fn try_new(名前: String) -> Result<Self, 再生の選択肢の名前の生成Error> {
        if 名前.is_empty() {
            return Err(再生の選択肢の名前の生成Error::空の名前);
        }
        Ok(Self { 名前 })
    }

    /// 表示・保存に使う名前を貸す。
    pub fn 名前(&self) -> &str {
        &self.名前
    }
}
