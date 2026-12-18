//! @explain @contract @purpose @rejected 1フレームぶんの重ね描きの線と三角形の入力。線は頂点2つで1本、三角形は頂点3つで1つであり、端数の出た不正な配列は作れない。
//! 頂点列を借用で持つのは、呼び出し元が毎フレーム使い回すスライスをそのまま渡し、渡すたびに新しく確保させないためである。
//!
//! 線と三角形を同じ型の2つの引数で受ける生成関数を置かないのは、引数の順序を取り違えても型が通ってしまうためである。
//! 何も描かない値から始め、名前のあるメソッドで線と三角形を1つずつ置き換えて作る。

use super::重ね描きの頂点;
use crate::error::重ね描きError;

/// @explain 1フレームぶんの重ね描きの線と三角形。`何も描かない`の値はパスを1本も積ませない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 重ね描きの線と面<'a> {
    線の頂点list: &'a [重ね描きの頂点],     // 2つずつで1本の線
    三角形の頂点list: &'a [重ね描きの頂点], // 3つずつで1つの三角形
}

impl<'a> 重ね描きの線と面<'a> {
    /// @explain 線も三角形も持たない値。視点ごとの入力は`with重ね描き`を呼ばなければこの値を持ち、レンダラーは重ね描きのパスを積まない。
    pub const fn empty() -> Self {
        Self {
            線の頂点list: &[], 三角形の頂点list: &[]
        }
    }

    /// @explain @contract 線の頂点一覧を置き換えた値を返す。頂点の数が2の倍数でなければ拒む。
    pub fn try_線を置き換える(self, 線の頂点list: &'a [重ね描きの頂点]) -> Result<Self, 重ね描きError> {
        if !線の頂点list.len().is_multiple_of(2) {
            return Err(重ね描きError::線の頂点の数が2の倍数でない(線の頂点list.len()));
        }
        Ok(Self { 線の頂点list, ..self })
    }

    /// @explain @contract 三角形の頂点一覧を置き換えた値を返す。頂点の数が3の倍数でなければ拒む。
    pub fn try_三角形を置き換える(self, 三角形の頂点list: &'a [重ね描きの頂点]) -> Result<Self, 重ね描きError> {
        if !三角形の頂点list.len().is_multiple_of(3) {
            return Err(重ね描きError::三角形の頂点の数が3の倍数でない(三角形の頂点list.len()));
        }
        Ok(Self { 三角形の頂点list, ..self })
    }

    pub fn 線の頂点list(&self) -> &'a [重ね描きの頂点] {
        self.線の頂点list
    }

    pub fn 三角形の頂点list(&self) -> &'a [重ね描きの頂点] {
        self.三角形の頂点list
    }

    /// @explain 線も三角形も持たないか。持たないフレームはパスを積まない。
    pub fn 何も描かないか(&self) -> bool {
        self.線の頂点list.is_empty() && self.三角形の頂点list.is_empty()
    }

    /// @explain 線と三角形の頂点の合計。レンダラーの容量と比べる数である。
    pub fn 頂点の総数(&self) -> usize {
        self.線の頂点list.len() + self.三角形の頂点list.len()
    }
}
