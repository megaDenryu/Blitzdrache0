//! 道具の種類の名前。型を作るときに、TypeScript の識別子の先頭に使えることを確かめる。

use crate::道具の種類の名前の生成Error;
use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Deserializer, Serialize};
use std::{borrow::Cow, fmt};

/// 道具の種類の名前とは、道具の通信の変換が名乗り、ブラウザが道具を名指すときに送る名前のことである。名前は TypeScript の識別子にも使える。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct 道具の種類の名前(Cow<'static, str>);

impl M不変Data for 道具の種類の名前 {}
impl MValueObject for 道具の種類の名前 {}

impl 道具の種類の名前 {
    /// 道具が名乗る名前の定数を作る。`const` の初期化でだけ呼ぶ。コンパイル時に評価され、不正な定数はコンパイルが止まる。実行時に呼ぶと不正な名前で panic になるため、実行時に作る名前は `try_new` を使う。
    pub const fn new(名前: &'static str) -> Self {
        assert!(識別子に使える名前か(名前), "道具が名乗る名前の定数は TypeScript の識別子に使える");
        Self(Cow::Borrowed(名前))
    }

    /// 外部の名前を確かめる。英字・下線・ドル記号・ひらがな・カタカナ・漢字と、先頭以外の ASCII 数字を受け付ける。
    pub fn try_new(名前: &str) -> Result<Self, 道具の種類の名前の生成Error> {
        if !識別子に使える名前か(名前) {
            return Err(道具の種類の名前の生成Error::from名前(名前));
        }
        Ok(Self(Cow::Owned(名前.to_owned())))
    }
}

impl fmt::Display for 道具の種類の名前 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for 道具の種類の名前 {
    fn deserialize<D: Deserializer<'de>>(デシリアライザ: D) -> Result<Self, D::Error> {
        let 名前 = String::deserialize(デシリアライザ)?;
        Self::try_new(&名前).map_err(serde::de::Error::custom)
    }
}

// UTF-8 の文字列だけを受ける。識別子に安全な文字の範囲を限定し、定数の構築と外部の文字列で同じ検査を使う。
const fn 識別子に使える名前か(名前: &str) -> bool {
    let バイト = 名前.as_bytes();
    let mut 位置 = 0;
    if バイト.is_empty() {
        return false;
    }
    while 位置 < バイト.len() {
        if matches!(バイト[位置], b'a'..=b'z' | b'A'..=b'Z' | b'_' | b'$') || (位置 > 0 && matches!(バイト[位置], b'0'..=b'9')) {
            位置 += 1;
            continue;
        }
        if 位置 + 2 >= バイト.len() || !matches!(バイト[位置 + 2], 0x80..=0xbf) {
            return false;
        }
        let 日本語の字か = match (バイト[位置], バイト[位置 + 1], バイト[位置 + 2]) {
            (0xe3, 0x81, 0x81..=0xbf) | (0xe3, 0x82, 0x80..=0x96) => true,
            (0xe3, 0x82, 0xa1..=0xbf) | (0xe3, 0x83, 0x80..=0xba) | (0xe3, 0x83, 0xbc..=0xbf) => true,
            (0xe4, 0xb8..=0xbf, _) | (0xe5..=0xe9, 0x80..=0xbf, _) => true,
            _ => false,
        };
        if !日本語の字か {
            return false;
        }
        位置 += 3;
    }
    true
}
