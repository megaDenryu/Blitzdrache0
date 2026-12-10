//! 書かれた参照: glTF の buffer と画像が持つ URI を、data: の URI・外部の参照・外の場所に分け、中身を取る。

use base64::{engine::general_purpose::STANDARD, Engine};

use crate::{参照の種類, 外部の参照, 外部の参照の中身Map, 外部の参照の解決Error};

const データURIの先頭: &str = "data:";
const 符号化の印: &str = ";base64";

/// 書かれた参照とは、glTF の buffer か画像に書かれた URI のことである。URI の中身を読む前に、指す先の種類を判定する。
#[derive(Debug, Clone, Copy)]
pub(crate) struct 書かれた参照<'a>(&'a str);

impl<'a> 書かれた参照<'a> {
    /// glTF に書かれた URI から作る。
    pub(crate) fn from書かれた表記(書かれた表記: &'a str) -> Self {
        Self(書かれた表記)
    }

    /// URI が指す先の種類を判定する。
    pub(crate) fn 種類を判定する(&self) -> 参照の種類 {
        if self.0.starts_with(データURIの先頭) {
            return 参照の種類::データURI;
        }
        let 絶対パスか = self.0.starts_with('/') || self.0.starts_with('\\');
        match self.0.split_once(':') {
            Some((前, _)) if プロトコル名の書き方か(前) => 参照の種類::許可しない参照先,
            _ if 絶対パスか => 参照の種類::許可しない参照先,
            _ => 参照の種類::相対パス,
        }
    }

    /// 外部の参照の一覧に載せる参照にする。外部の参照なら `%` の符号化を戻して返し、data: の URI なら None を返す。外の場所を指すか、符号化を戻せなければ断る。
    pub(crate) fn try_to外部の参照(&self) -> Result<Option<外部の参照>, 外部の参照の解決Error> {
        match self.種類を判定する() {
            参照の種類::データURI => Ok(None),
            参照の種類::許可しない参照先 => Err(外部の参照の解決Error::外の場所を指す参照 { 参照の表記: self.0.to_owned() }),
            参照の種類::相対パス => {
                let 相対パスの表記 = urlencoding::decode(self.0).map_err(|_| 外部の参照の解決Error::参照の表記を読めない { 参照の表記: self.0.to_owned() })?;
                Ok(Some(外部の参照::from参照の表記と相対パスの表記(self.0.to_owned(), 相対パスの表記.into_owned())))
            }
        }
    }

    /// 参照が指す中身を取る。data: の URI は復号し、外部の参照は表から取り、許可しない参照先は断る。
    pub(crate) fn try_中身を解決する(&self, 参照元: &str, 中身map: &外部の参照の中身Map) -> Result<Vec<u8>, 外部の参照の解決Error> {
        match self.種類を判定する() {
            参照の種類::データURI => self.try_データを読む(参照元),
            参照の種類::相対パス => 中身map
                .中身(self.0)
                .map(<[u8]>::to_vec)
                .ok_or_else(|| 外部の参照の解決Error::参照の中身が渡されていない { 参照の表記: self.0.to_owned() }),
            参照の種類::許可しない参照先 => Err(外部の参照の解決Error::外の場所を指す参照 { 参照の表記: self.0.to_owned() }),
        }
    }

    fn try_データを読む(&self, 参照元: &str) -> Result<Vec<u8>, 外部の参照の解決Error> {
        let 失敗 = |理由: String| 外部の参照の解決Error::データURIを読めない { 参照元: 参照元.to_owned(), 理由 };
        let (見出し, 本文) = self.0[データURIの先頭.len()..].split_once(',').ok_or_else(|| 失敗("コンマが無い".to_owned()))?;
        if !見出し.ends_with(符号化の印) {
            return Err(失敗("base64 でない data: の URI は読まない".to_owned()));
        }
        STANDARD.decode(本文).map_err(|理由| 失敗(理由.to_string()))
    }
}

// URI のプロトコル名(scheme)の書き方(英字で始まり、英数字と + - . だけが続く)か。
fn プロトコル名の書き方か(文字列: &str) -> bool {
    let mut 文字list = 文字列.chars();
    文字list.next().is_some_and(|先頭| 先頭.is_ascii_alphabetic()) && 文字list.all(|文字| 文字.is_ascii_alphanumeric() || "+-.".contains(文字))
}
