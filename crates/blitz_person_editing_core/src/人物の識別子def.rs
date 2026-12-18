//! @explain @contract 人物の識別子: 人物定義の見出しのキャラのID。人物を指す唯一のキーであり、名前を変えても変わらない。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};
use blitz_editor_core::乱数の128ビット値;

use crate::人物の識別子の生成Error;

/// @explain 人物の識別子とは、人物を指す、128ビットの UUID を小文字の16進とハイフンの36文字(8-4-4-4-12)で書いた文字列のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 人物の識別子 {
    文字列: String,
}

impl M不変Data for 人物の識別子 {}
impl MValueObject for 人物の識別子 {}
impl MEntityIdentifier for 人物の識別子 {}

// @explain ハイフンを置く位置(0から数える)と、全体の文字数。
const ハイフンの位置: [usize; 4] = [8, 13, 18, 23];
const 文字数: usize = 36;
const バージョンのバイトの位置: usize = 6; // UUID バージョン4を作るときに、バージョンを上位の4ビットへ書くバイト(0から数える)
const 変種のバイトの位置: usize = 8; // UUID バージョン4を作るときに、変種を上位の2ビットへ書くバイト
const ハイフンを前に置くバイトの位置: [usize; 4] = [4, 6, 8, 10]; // バイトを2桁ずつ書くとき、手前にハイフンを置くバイト

impl 人物の識別子 {
    /// @contract 文字列から作る。小文字の16進とハイフンの36文字(8-4-4-4-12)でなければ断る。
    pub fn try_new(文字列: String) -> Result<Self, 人物の識別子の生成Error> {
        if !Self::形が合うか(&文字列) {
            return Err(人物の識別子の生成Error::from文字列(文字列));
        }
        Ok(Self { 文字列 })
    }

    /// @explain 乱数の128ビット値から、UUID バージョン4(バージョンの4ビットを4、変種の2ビットを2進の10にしたもの)を作り、小文字の16進とハイフンの36文字(8-4-4-4-12)で書いた新しい識別子を作る。新しく作る人物と、名前を付けて保存した人物に振る。
    pub fn from乱数の128ビット値(乱数: 乱数の128ビット値) -> Self {
        let mut バイト列 = 乱数.toバイト列();
        バイト列[バージョンのバイトの位置] = (バイト列[バージョンのバイトの位置] & 0x0f) | 0x40;
        バイト列[変種のバイトの位置] = (バイト列[変種のバイトの位置] & 0x3f) | 0x80;
        let mut 文字列 = String::with_capacity(文字数);
        for (位置, バイト) in バイト列.iter().enumerate() {
            if ハイフンを前に置くバイトの位置.contains(&位置) {
                文字列.push('-');
            }
            文字列.push_str(&format!("{バイト:02x}"));
        }
        Self { 文字列 }
    }

    pub fn 文字列(&self) -> &str {
        &self.文字列
    }

    fn 形が合うか(文字列: &str) -> bool {
        文字列.len() == 文字数
            && 文字列
                .bytes()
                .enumerate()
                .all(|(位置, 字)| if ハイフンの位置.contains(&位置) { 字 == b'-' } else { 字.is_ascii_digit() || (b'a'..=b'f').contains(&字) })
    }
}
