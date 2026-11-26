//! 見出しを確かめ、件の構造を前から読む。構造が成り立った最後の件から候補にし、本体の CRC-32 と目録を確かめる。候補より前の塊は、目録が指すものを位置から読む。
//! 採った件より前の件の CRC-32 と目録は確かめない。
//! 読み元の終端で候補の本体や目録の塊を読めなければ、候補を1つ前の件へ替える。

#[cfg(test)]
#[path = "容れ物の読み手足場tests.rs"]
mod 容れ物の読み手足場tests;

use super::to長さのu64;
use super::件の本体の読み手def::件の本体の読み手;
use super::件の構造def::{件の構造, 塊の位置Map};
use super::容れ物の読み元def::{件の読みの中断, 容れ物の読み元};
use crate::{容れ物のreadError, 容れ物の見出し, 読んだ容れ物};

pub(super) enum 容れ物の読みの失敗<入出力> {
    読めない(容れ物のreadError),
    入出力(入出力),
}

pub(super) struct 容れ物の読み手<元: 容れ物の読み元> {
    読み元: 元,
}

impl<元: 容れ物の読み元> 容れ物の読み手<元> {
    pub(super) fn from読み元(読み元: 元) -> Self {
        Self { 読み元 }
    }

    pub(super) fn try_read容れ物(mut self, 見出し: &容れ物の見出し) -> Result<読んだ容れ物, 容れ物の読みの失敗<元::入出力Error>> {
        self.check見出し(見出し)?;
        let (件list, 塊の位置map) = self.try_read件の構造()?;
        for 件 in 件list.iter().rev() {
            let 候補 = 件の本体の読み手::try_read件の本体(&mut self.読み元, 件, &塊の位置map)
                .and_then(|読んだ件| 読んだ件.try_into読んだ容れ物(&mut self.読み元, 件, &塊の位置map));
            match 候補 {
                Ok(容れ物) => return Ok(容れ物),
                Err(件の読みの中断::採らない) => {}
                Err(件の読みの中断::入出力(失敗)) => return Err(容れ物の読みの失敗::入出力(失敗)),
            }
        }
        Err(容れ物の読みの失敗::読めない(容れ物のreadError::採れる件が無い))
    }

    // 短いファイルでも先頭のバイトを渡し、以前の JSON 形式を見出しの確認で見分ける。
    fn check見出し(&mut self, 見出し: &容れ物の見出し) -> Result<(), 容れ物の読みの失敗<元::入出力Error>> {
        let 長さ = self.読み元.長さ().min(to長さのu64(容れ物の見出し::バイト数));
        let 先頭 = match self.読み元.try_範囲を読む(0..長さ) {
            Ok(先頭) => 先頭,
            Err(件の読みの中断::採らない) => Vec::new(),
            Err(件の読みの中断::入出力(失敗)) => return Err(容れ物の読みの失敗::入出力(失敗)),
        };
        見出し.check先頭のバイト列(&先頭).map_err(容れ物の読みの失敗::読めない)
    }

    fn try_read件の構造(&mut self) -> Result<(Vec<件の構造>, 塊の位置Map), 容れ物の読みの失敗<元::入出力Error>> {
        let mut 位置 = to長さのu64(容れ物の見出し::バイト数);
        let mut 件list = Vec::new();
        let mut 塊の位置map = 塊の位置Map::new();
        while 位置 < self.読み元.長さ() {
            let (件, 件の塊の位置map) = match 件の構造::try_read(&mut self.読み元, 位置) {
                Ok(件と塊の位置) => 件と塊の位置,
                Err(件の読みの中断::採らない) => break,
                Err(件の読みの中断::入出力(失敗)) => return Err(容れ物の読みの失敗::入出力(失敗)),
            };
            if 件の塊の位置map.keys().any(|識別子| 塊の位置map.contains_key(識別子)) {
                break;
            }
            位置 = 件.本体().end;
            塊の位置map.extend(件の塊の位置map);
            件list.push(件);
        }
        Ok((件list, 塊の位置map))
    }
}
