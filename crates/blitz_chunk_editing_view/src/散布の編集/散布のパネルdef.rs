//! @see `_doc/設計/ネイティブ版エディターの使い方.md`「4.6 建物」「4.7 植生散布」「5.4 建物を動かす・回す」。

use blitz_chunk_editing_core::散布の位置の計算::散布の最小間隔;
use blitz_design::{MValueObject, M不変Data};
use sengen_egui::ノード;

use crate::{散布のパネルが求める操作, 散布のパネルの変更, 散布の表示内容};

#[path = "散布のパネルdef/散布のパネルの木.rs"]
mod 散布のパネルの木;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct 散布のパネル {
    表示内容: 散布の表示内容,
    動かしている最小間隔: Option<散布の最小間隔>,
}

impl M不変Data for 散布のパネル {}
impl MValueObject for 散布のパネル {}

impl 散布のパネル {
    #[must_use]
    pub fn apply変更(&self, 変更: 散布のパネルの変更) -> Self {
        match 変更 {
            散布のパネルの変更::表示内容を受けた(表示内容) => Self { 表示内容, ..Self::default() },
            散布のパネルの変更::最小間隔のつまみを動かした(間隔) => Self {
                動かしている最小間隔: Some(間隔),
                ..self.clone()
            },
            散布のパネルの変更::最小間隔のつまみを離した(_) => Self {
                動かしている最小間隔: None, ..self.clone()
            },
            散布のパネルの変更::再ベイクを押した => self.clone(),
        }
    }

    pub fn 変更が求める操作(&self, 変更: &散布のパネルの変更) -> Option<散布のパネルが求める操作> {
        match 変更 {
            散布のパネルの変更::最小間隔のつまみを動かした(_) | 散布のパネルの変更::表示内容を受けた(_) => None,
            散布のパネルの変更::最小間隔のつまみを離した(間隔) => {
                let 今の間隔 = self.表示内容.散布の設定().map(|設定| 設定.最小間隔());
                (今の間隔 != Some(*間隔)).then_some(散布のパネルが求める操作::散布の最小間隔を変える(*間隔))
            }
            散布のパネルの変更::再ベイクを押した => Some(散布のパネルが求める操作::散布の種を1つ進める),
        }
    }

    fn つまみに出す最小間隔(&self) -> Option<散布の最小間隔> {
        self.動かしている最小間隔.or_else(|| self.表示内容.散布の設定().map(|設定| 設定.最小間隔()))
    }

    pub fn 植生散布の項目を組む(&self) -> ノード<散布のパネルの変更> {
        散布のパネルの木::植生散布の項目を組む(&self.表示内容, self.つまみに出す最小間隔())
    }
}
