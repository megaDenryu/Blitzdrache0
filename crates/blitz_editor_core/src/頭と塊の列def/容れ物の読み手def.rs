//! 見出しを確かめ、件の構造を前から読む。構造が成り立った最後の件から候補にし、先読みしながら本体の CRC-32 と目録を確かめる。候補より前の塊は、目録が指すものを位置から読む。
//! 層3では候補にした件の本体から CRC-32 を計算し、その件の目録を確かめる。前の件から読む塊の中身が壊れていても層3では見つからない。モデルの区画の PNG は層4で PNG のチャンクごとの CRC によって破損が見つかるが、形の JSON の破損は復号で見つからないことがある。
//! 読み元の終端で候補の本体や目録の塊を読めなければ、候補を1つ前の件へ替える。読み込みに必要なメモリを確保できない場合は、開けない理由をその場で返す。

use super::バイト数をu64へ変換する;
use super::ファイル内の範囲def::ファイル内の範囲;
use super::件の本体の読み手def::件の本体の読み手;
use super::件の構造の列def::件の構造の列;
use super::容れ物の読み元def::{件の読み込みの中断, 容れ物の読み元};
use crate::{容れ物のreadError, 容れ物の見出し, 容れ物の読み込み結果};

pub(super) enum 容れ物の読み手のreadError<入出力> {
    読めない(容れ物のreadError),
    入出力(入出力),
}

pub(super) struct 容れ物の読み手<読み元の型: 容れ物の読み元> {
    読み元: 読み元の型,
}

impl<読み元の型: 容れ物の読み元> 容れ物の読み手<読み元の型> {
    pub(super) fn from読み元(読み元: 読み元の型) -> Self {
        Self { 読み元 }
    }

    pub(super) fn try_read容れ物(mut self, 見出し: &容れ物の見出し) -> Result<容れ物の読み込み結果, 容れ物の読み手のreadError<読み元の型::入出力Error>> {
        self.check見出し(見出し)?;
        let 件list = self.try_read件の構造()?;
        for 候補 in 件list.iter候補() {
            let 結果 = 件の本体の読み手::try_read件の本体(&mut self.読み元, &候補)
                .and_then(|読んだ件| 読んだ件.try_read容れ物の読み込み結果(&mut self.読み元, &候補));
            match 結果 {
                Ok(容れ物) => return Ok(容れ物),
                Err(件の読み込みの中断::内容不備) => {}
                Err(件の読み込みの中断::メモリを確保できない) => return Err(容れ物の読み手のreadError::読めない(容れ物のreadError::メモリを確保できない)),
                Err(件の読み込みの中断::入出力(失敗)) => return Err(容れ物の読み手のreadError::入出力(失敗)),
            }
        }
        Err(容れ物の読み手のreadError::読めない(容れ物のreadError::採れる件が無い))
    }

    // 短いファイルでも先頭のバイト列を渡し、以前の JSON 形式を見出しの確認で見分ける。
    fn check見出し(&mut self, 見出し: &容れ物の見出し) -> Result<(), 容れ物の読み手のreadError<読み元の型::入出力Error>> {
        let 長さ = self.読み元.長さ().min(バイト数をu64へ変換する(容れ物の見出し::バイト数));
        let 先頭のバイト列 = match self.読み元.try_read指定範囲(ファイル内の範囲::fromファイルの長さ(長さ)) {
            Ok(バイト列) => バイト列,
            Err(件の読み込みの中断::内容不備) => Vec::new(),
            Err(件の読み込みの中断::メモリを確保できない) => return Err(容れ物の読み手のreadError::読めない(容れ物のreadError::メモリを確保できない)),
            Err(件の読み込みの中断::入出力(失敗)) => return Err(容れ物の読み手のreadError::入出力(失敗)),
        };
        見出し.check先頭のバイト列(&先頭のバイト列).map_err(容れ物の読み手のreadError::読めない)
    }

    fn try_read件の構造(&mut self) -> Result<件の構造の列, 容れ物の読み手のreadError<読み元の型::入出力Error>> {
        let mut 位置 = バイト数をu64へ変換する(容れ物の見出し::バイト数);
        let mut 件list = 件の構造の列::default();
        while 位置 < self.読み元.長さ() {
            match 件list.try_read次の件(&mut self.読み元, 位置) {
                Ok(終わり) => 位置 = 終わり,
                Err(件の読み込みの中断::内容不備) => break,
                Err(件の読み込みの中断::メモリを確保できない) => return Err(容れ物の読み手のreadError::読めない(容れ物のreadError::メモリを確保できない)),
                Err(件の読み込みの中断::入出力(失敗)) => return Err(容れ物の読み手のreadError::入出力(失敗)),
            }
        }
        Ok(件list)
    }
}
