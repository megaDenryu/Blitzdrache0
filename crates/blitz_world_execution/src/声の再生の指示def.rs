//! @explain @purpose @see 声の再生の指示: ゲームが描画機会ごとに答える「今、声の通り道で鳴っているべき声」の値。ゲームに依らない語彙であり、音のクレートを知らない。
//! 出来事でなく状態として渡す理由は、1描画に刻みが0回のことも2回以上のこともあり、出来事を描画への供給で運ぶと取りこぼすか二重になるためである。
//! 参照: `_doc/設計/音の世界と声の再生.md`

#[path = "声の再生の指示def/声を出した回def.rs"]
mod 声を出した回def;

pub use 声を出した回def::声を出した回;

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::声の素材の識別子;

/// @explain @contract 声の再生の指示とは、今鳴っているべき声の素材の識別子と、その声を出した回の組のことである。会話が開いている間はある。ホストは、前回反映した指示と違うときだけ、鳴らし直すか止める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 声の再生の指示 {
    素材: 声の素材の識別子,
    出した回: 声を出した回,
}

impl M不変Data for 声の再生の指示 {}
impl MValueObject for 声の再生の指示 {}

impl 声の再生の指示 {
    pub fn new(素材: 声の素材の識別子, 出した回: 声を出した回) -> Self {
        Self { 素材, 出した回 }
    }

    pub fn 素材(&self) -> 声の素材の識別子 {
        self.素材
    }

    pub fn 出した回(&self) -> 声を出した回 {
        self.出した回
    }
}
