//! json読み手: 1行のJSONを値に読む。値の種類を先頭の字で選び、配列とオブジェクトは要素を再帰で読む。文字列の逃がし記号は `json文字列の読み手` が読む。

use super::json字の列def::json字の列;
use super::json値def::{json項目, json値};
use super::json文字列の読み手def::json文字列の読み手;
use super::jsonの読み取りerrordef::jsonの読み取りError;

pub(super) struct json読み手 {
    字の列: json字の列,
}

impl json読み手 {
    pub(super) fn new(表記: &str) -> Self {
        Self { 字の列: json字の列::new(表記) }
    }

    /// 値を1つ読み、その後ろに字が残っていないことを確かめる。
    pub(super) fn try_全体を読む(mut self) -> Result<json値, jsonの読み取りError> {
        let 値 = self.try_値を読む()?;
        self.字の列.空白を飛ばす();
        if self.字の列.終わったか() { Ok(値) } else { Err(self.字の列.誤り("値の後ろに字が残っている")) }
    }

    fn try_値を読む(&mut self) -> Result<json値, jsonの読み取りError> {
        self.字の列.空白を飛ばす();
        match self.字の列.次の字() {
            Some('{') => self.try_オブジェクトを読む(),
            Some('[') => self.try_配列を読む(),
            Some('"') => json文字列の読み手::new(&mut self.字の列).try_読む().map(json値::文字列),
            Some(字) if 字 == '-' || 字.is_ascii_digit() => {
                self.字の列.続く字を取る(|字| 字.is_ascii_digit() || "+-.eE".contains(字));
                Ok(json値::数)
            },
            Some(_) => self.try_語を読む(),
            None => Err(self.字の列.誤り("値が途中で終わった")),
        }
    }

    fn try_語を読む(&mut self) -> Result<json値, jsonの読み取りError> {
        match self.字の列.続く字を取る(|字| 字.is_ascii_alphabetic()).as_str() {
            "true" | "false" => Ok(json値::真偽),
            "null" => Ok(json値::空),
            _ => Err(self.字の列.誤り("知らない語")),
        }
    }

    fn try_配列を読む(&mut self) -> Result<json値, jsonの読み取りError> {
        self.字の列.try_字を読む('[')?;
        let mut 要素list = Vec::new();
        if self.閉じ括弧なら読み進める(']') {
            return Ok(json値::配列(要素list));
        }
        loop {
            要素list.push(self.try_値を読む()?);
            if self.try_区切りか閉じ括弧を読む(']')? {
                return Ok(json値::配列(要素list));
            }
        }
    }

    fn try_オブジェクトを読む(&mut self) -> Result<json値, jsonの読み取りError> {
        self.字の列.try_字を読む('{')?;
        let mut 項目list = Vec::new();
        if self.閉じ括弧なら読み進める('}') {
            return Ok(json値::対象(項目list));
        }
        loop {
            self.字の列.空白を飛ばす();
            let 名前 = json文字列の読み手::new(&mut self.字の列).try_読む()?;
            self.字の列.空白を飛ばす();
            self.字の列.try_字を読む(':')?;
            項目list.push(json項目::new(名前, self.try_値を読む()?));
            if self.try_区切りか閉じ括弧を読む('}')? {
                return Ok(json値::対象(項目list));
            }
        }
    }

    // 空白を飛ばして次が閉じ括弧なら、それを読み進めて真を返す。要素が空の配列とオブジェクトを見分ける。
    fn 閉じ括弧なら読み進める(&mut self, 閉じ括弧: char) -> bool {
        self.字の列.空白を飛ばす();
        let 閉じるか = self.字の列.次の字() == Some(閉じ括弧);
        if 閉じるか {
            self.字の列.進める();
        }
        閉じるか
    }

    // 要素と要素の間の `,` なら偽、閉じ括弧なら真を返す。どちらでもなければ断る。
    fn try_区切りか閉じ括弧を読む(&mut self, 閉じ括弧: char) -> Result<bool, jsonの読み取りError> {
        self.字の列.空白を飛ばす();
        match self.字の列.次の字() {
            Some(',') => {
                self.字の列.進める();
                Ok(false)
            }
            Some(字) if 字 == 閉じ括弧 => {
                self.字の列.進める();
                Ok(true)
            }
            _ => Err(self.字の列.誤り("`,` か閉じ括弧が要る")),
        }
    }
}
