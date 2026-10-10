//! 版ごとに違う要素の読み方を1つにまとめた値。担当するのは、テクスチャ1件の読み方と材質1件の読み方と静的物理形状の節の読み方が
//! 必ず同じ版から同時に決まることである。
//!
//! 3つを別々の引数で配らないのは、版6の材質の読み方へ版4のテクスチャの読み方を渡す組み合わせが、
//! 呼び出し側の書き間違いだけで成立してしまうためである。

use super::material_kind::{try_版5までの材質1件を読む, try_版6の材質1件を読む, 材質1件を読む工程};
use super::static_shape::{try_版6までの静的物理形状を読む, try_版7の静的物理形状を読む, 静的物理形状の節を読む工程};
use super::texture::{try_版4までのテクスチャを読む, try_版5のテクスチャを読む, テクスチャを読む工程};

#[derive(Clone, Copy)]
pub(in crate::asset::runtime_format::scene) struct 版ごとの要素の読み方 {
    テクスチャ1件を読む処理: テクスチャを読む工程,
    材質1件を読む処理: 材質1件を読む工程,
    静的物理形状の節を読む処理: 静的物理形状の節を読む工程,
}

impl 版ごとの要素の読み方 {
    pub(in crate::asset::runtime_format::scene) const fn 版4() -> Self {
        Self {
            テクスチャ1件を読む処理: try_版4までのテクスチャを読む,
            材質1件を読む処理: try_版5までの材質1件を読む,
            静的物理形状の節を読む処理: try_版6までの静的物理形状を読む,
        }
    }

    pub(in crate::asset::runtime_format::scene) const fn 版5() -> Self {
        Self {
            テクスチャ1件を読む処理: try_版5のテクスチャを読む,
            材質1件を読む処理: try_版5までの材質1件を読む,
            静的物理形状の節を読む処理: try_版6までの静的物理形状を読む,
        }
    }

    pub(in crate::asset::runtime_format::scene) const fn 版6() -> Self {
        Self {
            テクスチャ1件を読む処理: try_版5のテクスチャを読む,
            材質1件を読む処理: try_版6の材質1件を読む,
            静的物理形状の節を読む処理: try_版6までの静的物理形状を読む,
        }
    }

    pub(in crate::asset::runtime_format::scene) const fn 版7() -> Self {
        Self {
            テクスチャ1件を読む処理: try_版5のテクスチャを読む,
            材質1件を読む処理: try_版6の材質1件を読む,
            静的物理形状の節を読む処理: try_版7の静的物理形状を読む,
        }
    }

    pub(super) const fn テクスチャ1件を読む処理(self) -> テクスチャを読む工程 {
        self.テクスチャ1件を読む処理
    }

    pub(super) const fn 材質1件を読む処理(self) -> 材質1件を読む工程 {
        self.材質1件を読む処理
    }

    pub(in crate::asset::runtime_format::scene) const fn 静的物理形状の節を読む処理(self) -> 静的物理形状の節を読む工程 {
        self.静的物理形状の節を読む処理
    }
}
