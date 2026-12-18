//! @explain @purpose @see 各項目の使用量を足して現在のRAM・VRAM使用量を導出する。使用量を保管せず毎回導出するため、状態遷移のたびに
//! 使用量も更新する義務が生まれず、片方だけ更新した状態が存在しない。各項目の使用量の導出は`チャンク台帳の項目`が持つ。
//! 参照: `_doc/設計/チャンクストリーミング.md`

use super::チャンク台帳;

use crate::streaming::{ストリーミングメモリ量def::ストリーミングメモリ量, チャンク台帳の更新error::チャンク台帳の更新Error};

impl チャンク台帳 {
    pub fn try_calc現在使用量(&self) -> Result<ストリーミングメモリ量, チャンク台帳の更新Error> {
        let mut 合計 = ストリーミングメモリ量::default();
        for 項目 in self.登録map.values() {
            合計 = 合計.加算する(項目.to使用量()).ok_or(チャンク台帳の更新Error::使用量超過)?;
        }
        Ok(合計)
    }
}
