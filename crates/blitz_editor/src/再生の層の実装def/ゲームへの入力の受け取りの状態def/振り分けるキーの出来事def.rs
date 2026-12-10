//! 振り分けるキーの出来事: 再生中の入力の振り分けが読む、キー1つの出来事。人のキーの出来事(winit の `KeyEvent`)からも、開発用の起動が行わせるキーの操作からも作り、どちらも同じ振り分けを通す。
//! winit の `KeyEvent` は winit の外から作れないため、振り分けは `KeyEvent` を読まず、この値を読む。振り分けが読むのは、キーボード上の物理位置と、押したか離したかと、押し続けによる繰り返しかの3つだけである。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_host::キーの操作;
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::PhysicalKey;

use crate::起動の入口::メインのウインドウへのキーの操作;

/// 振り分けるキーの出来事とは、キーボード上の物理位置と、押したか離したかと、押し続けによる繰り返しかの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::再生の層の実装def) struct 振り分けるキーの出来事 {
    キー: PhysicalKey,
    状態: ElementState,
    繰り返しか: bool, // 押し続けによって OS が繰り返し送った押下入力か。開発用の起動のキーの操作は繰り返さない
}

impl M不変Data for 振り分けるキーの出来事 {}
impl MValueObject for 振り分けるキーの出来事 {}

impl 振り分けるキーの出来事 {
    /// 人がキーを操作したときの winit のキーの出来事から作る。
    pub(super) fn from_winitのキーの出来事(出来事: &KeyEvent) -> Self {
        Self {
            キー: 出来事.physical_key,
            状態: 出来事.state,
            繰り返しか: 出来事.repeat,
        }
    }

    /// 開発用の起動が行わせるキーの操作から作る。繰り返しではない。
    pub(super) fn fromキーの操作(操作: メインのウインドウへのキーの操作) -> Self {
        let (コード, 状態) = match 操作 {
            メインのウインドウへのキーの操作::押す(コード) => (コード, ElementState::Pressed),
            メインのウインドウへのキーの操作::離す(コード) => (コード, ElementState::Released),
        };
        Self {
            キー: PhysicalKey::Code(コード),
            状態,
            繰り返しか: false,
        }
    }

    /// キーボード上の物理位置。
    pub(super) fn キー(&self) -> PhysicalKey {
        self.キー
    }

    /// 押したか離したか。
    pub(super) fn 状態(&self) -> ElementState {
        self.状態
    }

    /// 押し続けたために繰り返し送られた押し下げか。
    pub(super) fn 繰り返しか(&self) -> bool {
        self.繰り返しか
    }

    /// ゲームの入力層へ渡すキーの操作。キーボード上の物理位置を winit がキーコードとして識別できないキーなら None を返す(人のキーの出来事を取り込むときと同じく読み捨てる)。
    pub(super) fn toゲームへのキーの操作(&self) -> Option<キーの操作> {
        let PhysicalKey::Code(コード) = self.キー else {
            return None;
        };
        Some(match self.状態 {
            ElementState::Pressed => キーの操作::押す(コード),
            ElementState::Released => キーの操作::離す(コード),
        })
    }
}
