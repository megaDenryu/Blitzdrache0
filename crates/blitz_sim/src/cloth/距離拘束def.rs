//! @explain @see @purpose @contract 距離拘束: 2粒子間の静止距離を保つ拘束(構造+せん断。曲げ拘束は対象外。判断52)。
//! 種類を持つのは、構造とせん断で別のコンプライアンスを持てるようにするためである(Issue #36「物性」)。
//! コンプライアンスそのものは`布の物性`が種類ごとに1つ持ち、拘束の1本1本には写さない。
//! 布データは作った後に値が変わらないため、フィールドは私有にし、作るのは布の生成の中だけにする。

use crate::xpbd::静止長;

/// @explain 構造は縦横の隣接、せん断は斜めの隣接を結ぶ拘束である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 距離拘束Kind {
    構造,
    せん断,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 距離拘束 {
    粒子a添字: u32,
    粒子b添字: u32,
    静止長: 静止長,
    種類: 距離拘束Kind,
}

impl 距離拘束 {
    pub(super) fn new(粒子a添字: u32, 粒子b添字: u32, 静止長: 静止長, 種類: 距離拘束Kind) -> Self {
        Self {
            粒子a添字, 粒子b添字, 静止長, 種類
        }
    }

    pub fn 粒子a添字(&self) -> u32 {
        self.粒子a添字
    }

    pub fn 粒子b添字(&self) -> u32 {
        self.粒子b添字
    }

    pub fn 静止長(&self) -> 静止長 {
        self.静止長
    }

    pub fn 種類(&self) -> 距離拘束Kind {
        self.種類
    }
}
