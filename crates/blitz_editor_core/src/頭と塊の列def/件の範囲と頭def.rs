//! 容れ物のファイルの中の1つの件の範囲と、その件の頭の組。ファイルの最後の件がこの範囲と頭を持ち、容れ物の書き込み済み情報がこれを保持する。
//! 末尾へ足す前に、ファイルの最後の件の位置から読んだ頭が、保持している頭と同じかを確認し、同じ長さの別のファイルへ足さないために使う。件の頭は、ファイルへ書いたとおりのバイト列で持つ件の頭の型であり、比べる相手のファイルから読んだ頭も同じ型へ読む。
//! 参照: `_doc/設計/モデル編集の保存と開く速さ/明示の保存を末尾へ足す実装の設計.md`「判断3」。

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use blitz_design::{MValueObject, M不変Data};

use super::ファイル内の範囲def::ファイル内の範囲;
use super::件の頭def::件の頭;

/// 件の範囲と頭とは、容れ物のファイルの中で件が占める範囲と、その件の頭の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 件の範囲と頭 {
    範囲: ファイル内の範囲,
    頭: 件の頭,
}

impl M不変Data for 件の範囲と頭 {}
impl MValueObject for 件の範囲と頭 {}

impl 件の範囲と頭 {
    pub(super) fn from範囲と頭(範囲: ファイル内の範囲, 頭: 件の頭) -> Self {
        Self { 範囲, 頭 }
    }

    // 件が終わる位置。この件がファイルの最後の件なら、ファイルの大きさと等しい。
    pub(crate) fn 終わりの位置(&self) -> u64 {
        self.範囲.終わり()
    }

    pub(super) fn 頭(&self) -> 件の頭 {
        self.頭
    }

    // 開いたファイルの、この件が始まる位置から件の頭のバイト数だけ読んで、件の頭にする。ファイルが短くて読めないときは失敗を返す。
    pub(super) fn try_readこの件の位置の頭(&self, ファイル: &mut File) -> std::io::Result<件の頭> {
        let mut バイト列 = [0u8; 件の頭::バイト数];
        ファイル.seek(SeekFrom::Start(self.範囲.先頭()))?;
        ファイル.read_exact(&mut バイト列)?;
        Ok(件の頭::fromバイト列(バイト列))
    }
}
