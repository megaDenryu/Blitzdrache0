//! @explain @purpose テストの準備: 順序を観測するテスト用のゲームが呼ばれた処理を表す語彙と、その処理を順に書き足す共有の記録。
//! 周期は2つあり、宣言の並びを間隔の昇順にしない。宣言の並びを逆に回す書き換えと、間隔の順に回す書き換えを、記録の順序の違いで見分けるためである。

use std::cell::RefCell;
use std::rc::Rc;

use super::ゲームの規則def::{ゲームの周期, 周期の宣言, 周期の間隔};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum テスト用の周期Kind {
    三刻みに一度,
    二刻みに一度,
}

impl ゲームの周期 for テスト用の周期Kind {
    const 宣言の並び: &'static [周期の宣言<Self>] = &[周期の宣言::new(Self::三刻みに一度, 周期の間隔::from刻みの本数(3)), 周期の宣言::new(Self::二刻みに一度, 周期の間隔::from刻みの本数(2))];
}

/// @explain テストのゲームが呼ばれた処理。物理の後は、物理の前から受け取った値の通し番号を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 呼ばれた処理 {
    周期(テスト用の周期Kind),
    物理の前,
    物理の後(u64),
}

impl 呼ばれた処理 {
    /// @explain @contract 周期の呼び出しならその周期を返す。物理の前と物理の後なら`None`である。
    pub(super) fn 呼ばれた周期(self) -> Option<テスト用の周期Kind> {
        match self {
            Self::周期(周期) => Some(周期),
            Self::物理の前 | Self::物理の後(_) => None,
        }
    }
}

/// @explain テストのゲームが呼ばれた処理を順に書き足す共有の記録。ゲームとテストが同じ記録を指す。
#[derive(Clone)]
pub(super) struct 呼ばれた処理の記録(Rc<RefCell<Vec<呼ばれた処理>>>);

impl 呼ばれた処理の記録 {
    pub(super) fn new() -> Self {
        Self(Rc::new(RefCell::new(Vec::new())))
    }

    pub(super) fn set呼ばれた処理を末尾へ足す(&self, 処理: 呼ばれた処理) {
        self.0.borrow_mut().push(処理);
    }

    pub(super) fn 呼ばれた処理を取り出して空にする(&self) -> Vec<呼ばれた処理> {
        std::mem::take(&mut *self.0.borrow_mut())
    }
}
