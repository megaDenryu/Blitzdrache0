//! json字の列: 1行のJSONの字の並びと、読み進めた位置。値の読み取りと文字列の読み取りが同じ位置を進めるため、位置は1か所で持つ。

use super::jsonの読み取りerrordef::jsonの読み取りError;

pub(super) struct json字の列 {
    字list: Vec<char>,
    位置: usize,
}

impl json字の列 {
    pub(super) fn new(表記: &str) -> Self {
        Self { 字list: 表記.chars().collect(), 位置: 0 }
    }

    /// 読み進めた位置に理由を添えた誤り。
    pub(super) fn 誤り(&self, 事由: &'static str) -> jsonの読み取りError {
        jsonの読み取りError::new(self.位置, 事由)
    }

    /// 次の字。進めない。終わっていれば None である。
    pub(super) fn 次の字(&self) -> Option<char> {
        self.字list.get(self.位置).copied()
    }

    pub(super) fn 進める(&mut self) {
        self.位置 += 1;
    }

    pub(super) fn 空白を飛ばす(&mut self) {
        while self.次の字().is_some_and(char::is_whitespace) {
            self.進める();
        }
    }

    /// 次の字が期待どおりなら進める。違えば断る。
    pub(super) fn try_字を読む(&mut self, 期待: char) -> Result<(), jsonの読み取りError> {
        if self.次の字() == Some(期待) {
            self.進める();
            Ok(())
        } else {
            Err(self.誤り("期待した字が無い"))
        }
    }

    /// 次の字を取って進める。終わっていれば断る。
    pub(super) fn try_次の字を取る(&mut self, 事由: &'static str) -> Result<char, jsonの読み取りError> {
        let 字 = self.次の字().ok_or_else(|| self.誤り(事由))?;
        self.進める();
        Ok(字)
    }

    /// 条件に合う字が続く間の字を取る。
    pub(super) fn 続く字を取る(&mut self, 合うか: impl Fn(char) -> bool) -> String {
        let mut 字の並び = String::new();
        while let Some(字) = self.次の字().filter(|字| 合うか(*字)) {
            字の並び.push(字);
            self.進める();
        }
        字の並び
    }

    /// 全部を読み終えたか。
    pub(super) fn 終わったか(&self) -> bool {
        self.位置 >= self.字list.len()
    }
}
