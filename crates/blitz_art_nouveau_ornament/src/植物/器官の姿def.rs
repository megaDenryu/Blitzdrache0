//! 器官の姿。

use super::{器官の番号, 器官の絵, 基準の長さ, 開き};
use crate::幾何::{ずれ, 点, 角};
use crate::描く操作の列::{変換の行列, 描く操作の列, 線の端, 線の継ぎ目};

/// @proof @explain @purpose 器官の姿とは、ある時刻の1つの器官の、器官の絵・付け根の点・伸びる向き・開き・基準の長さのことである。
/// 絵を `&dyn` の参照で借りる、1回の呼び出しの中だけで使う見方の値なので、`M不変Data` を付けない(参照を持つ型は `M不変Data` になれない)。
/// 器官の図形は、開きが変わらないあいだ局所の座標のまま取っておき、揺れた点と向きの置く変換だけを適用し直せる。
#[derive(Debug, Clone, Copy)]
pub struct 器官の姿<'a> {
    番号: 器官の番号,
    奥行き: u32,
    絵: &'a dyn 器官の絵,
    点: 点,
    向き: 角,
    開き: 開き,
    基準: 基準の長さ,
}

impl<'a> 器官の姿<'a> {
    /// @explain @contract 集めた値から作る。作るのは場面の配置だけである。
    pub(super) fn from絵(番号: 器官の番号, 奥行き: u32, 絵: &'a dyn 器官の絵, 点: 点, 向き: 角, 開き: 開き, 基準: 基準の長さ) -> Self {
        Self {
            番号, 奥行き, 絵, 点, 向き, 開き, 基準
        }
    }

    pub const fn 番号(&self) -> 器官の番号 {
        self.番号
    }

    /// @explain @contract 根の茎の番号。小さいほど奥に描く。
    pub const fn 奥行き(&self) -> u32 {
        self.奥行き
    }

    /// @explain @contract 重ねる層。同じ奥行きの中で小さいほど奥に描く。
    pub fn 層(&self) -> u32 {
        self.絵.層()
    }

    /// @explain 付け根の点(揺れた茎の上の点)。
    pub const fn 点(&self) -> 点 {
        self.点
    }

    /// @explain 器官が付け根から伸びていく向き(茎の接線に器官の相対の向きを足した向き)。
    pub const fn 向き(&self) -> 角 {
        self.向き
    }

    pub const fn 開き(&self) -> 開き {
        self.開き
    }

    /// @explain @contract @see 局所の座標の絵を、描く操作の列へ書く。付け根が原点、伸びる向きが x の正の向きである。器官の絵へ渡す前に、線の端と継ぎ目を丸に決める(判断4)。
    pub fn 局所の絵を描く(&self, 列: &mut 描く操作の列) {
        列.set線の端(線の端::丸);
        列.set線の継ぎ目(線の継ぎ目::丸);
        self.絵.描く(列, self.開き, self.基準);
    }

    /// @explain 局所の座標を描く先の座標へ写す、置く変換。付け根の点への平行移動の内側に、伸びる向きの回転を掛ける。
    pub fn calc配置の変換(&self) -> 変換の行列 {
        変換の行列::default().with平行移動(ずれ::from成分(self.点.x(), self.点.y())).with回転(self.向き)
    }
}
