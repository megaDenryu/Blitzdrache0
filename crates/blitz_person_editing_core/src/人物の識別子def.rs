//! 人物の識別子: 人物定義の見出しのキャラのID。人物を指す唯一の鍵であり、名前を変えても変わらない。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::人物の識別子の生成Error;

/// 人物の識別子とは、人物を指す、128ビットの UUID を小文字の16進とハイフンの36文字(8-4-4-4-12)で書いた文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 人物の識別子 {
    文字列: String,
}

impl M不変Data for 人物の識別子 {}
impl MValueObject for 人物の識別子 {}
impl MEntityIdentifier for 人物の識別子 {}

// ハイフンを置く位置(0から数える)と、全体の文字数。
const ハイフンの位置: [usize; 4] = [8, 13, 18, 23];
const 文字数: usize = 36;

impl 人物の識別子 {
    /// 文字列から作る。小文字の16進とハイフンの36文字(8-4-4-4-12)でなければ断る。
    pub fn try_new(文字列: String) -> Result<Self, 人物の識別子の生成Error> {
        if !Self::形が合うか(&文字列) {
            return Err(人物の識別子の生成Error::from文字列(文字列));
        }
        Ok(Self { 文字列 })
    }

    /// 識別子の文字列。
    pub fn 文字列(&self) -> &str {
        &self.文字列
    }

    fn 形が合うか(文字列: &str) -> bool {
        文字列.len() == 文字数
            && 文字列.bytes().enumerate().all(|(位置, 字)| {
                if ハイフンの位置.contains(&位置) {
                    字 == b'-'
                } else {
                    字.is_ascii_digit() || (b'a'..=b'f').contains(&字)
                }
            })
    }
}
