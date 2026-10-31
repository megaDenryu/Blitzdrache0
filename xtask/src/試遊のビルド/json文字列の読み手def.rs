//! json文字列の読み手: 引用符で囲んだJSONの文字列1つを、逃がし記号を解いて読む。
//!
//! cargo が出すパスは `\\` の逃がし記号を含む。`\uXXXX` は、上位サロゲートに続く下位サロゲートを合わせて1つの字にする。

use super::json字の列def::json字の列;
use super::jsonの読み取りerrordef::jsonの読み取りError;

pub(super) struct json文字列の読み手<'列> {
    字の列: &'列 mut json字の列,
}

impl<'列> json文字列の読み手<'列> {
    pub(super) fn new(字の列: &'列 mut json字の列) -> Self {
        Self { 字の列 }
    }

    /// 開き引用符から閉じ引用符までを読み、中身を返す。
    pub(super) fn try_読む(&mut self) -> Result<String, jsonの読み取りError> {
        self.字の列.try_字を読む('"')?;
        let mut 中身 = String::new();
        loop {
            match self.字の列.try_次の字を取る("文字列が閉じていない")? {
                '"' => return Ok(中身),
                '\\' => 中身.push(self.try_逃がした字を読む()?),
                字 => 中身.push(字),
            }
        }
    }

    fn try_逃がした字を読む(&mut self) -> Result<char, jsonの読み取りError> {
        match self.字の列.try_次の字を取る("逃がし記号が途中で終わった")? {
            字 @ ('"' | '\\' | '/') => Ok(字),
            'n' => Ok('\n'),
            't' => Ok('\t'),
            'r' => Ok('\r'),
            'b' => Ok('\u{8}'),
            'f' => Ok('\u{c}'),
            'u' => self.try_unicodeの逃がし記号を読む(),
            _ => Err(self.字の列.誤り("知らない逃がし記号")),
        }
    }

    fn try_unicodeの逃がし記号を読む(&mut self) -> Result<char, jsonの読み取りError> {
        let 上位 = self.try_16進4桁を読む()?;
        let 符号位置 = if (0xD800..0xDC00).contains(&上位) {
            self.字の列.try_字を読む('\\')?;
            self.字の列.try_字を読む('u')?;
            let 下位 = self.try_16進4桁を読む()?;
            if !(0xDC00..0xE000).contains(&下位) {
                return Err(self.字の列.誤り("上位サロゲートに下位サロゲートが続かない"));
            }
            0x1_0000 + ((上位 - 0xD800) << 10) + (下位 - 0xDC00)
        } else {
            上位
        };
        char::from_u32(符号位置).ok_or_else(|| self.字の列.誤り("符号位置が字でない"))
    }

    fn try_16進4桁を読む(&mut self) -> Result<u32, jsonの読み取りError> {
        let mut 値 = 0_u32;
        for _ in 0..4 {
            let 字 = self.字の列.try_次の字を取る("16進の4桁が途中で終わった")?;
            let 桁 = 字.to_digit(16).ok_or_else(|| self.字の列.誤り("16進の字でない"))?;
            値 = 値 * 16 + 桁;
        }
        Ok(値)
    }
}
