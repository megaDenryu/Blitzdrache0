//! @explain @purpose 型についてのプリミティブな宣言の1件ずつの型。型の定義と、フィールドの型の表記と、エンティティの識別子の関連型の3つである。
//! 3つを同じファイルに置くのは、どれも `struct`・`enum`・`impl MEntity` という型の宣言から読む宣言であり、
//! 型のノードか型への参照と、宣言の出どころを持つ同じ形の値だからである。関数の役割の宣言は処理の宣言であるため別に置く。

use super::型の表記;
use crate::{宣言の出どころ, 設計概念の識別用情報, 設計概念ノード};

/// @explain `struct`・`enum` の宣言1件。その型のノードを立てる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 型の定義 {
    型: 設計概念ノード, // 宣言した型のノード
    出どころ: 宣言の出どころ,
}

/// @explain `struct`・`enum` のフィールド1つの型の表記。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct フィールドの型の表記の宣言 {
    持ち主: 設計概念の識別用情報, // フィールドを持つ型への参照
    表記: 型の表記,
    出どころ: 宣言の出どころ,
}

/// @explain `impl MEntity for 型 { type 識別子 = 表記; }` の1件。出どころは関連型の行を指す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct エンティティの識別子の関連型の宣言 {
    エンティティ: 設計概念の識別用情報, // `MEntity` を実装した型への参照
    表記: 型の表記,                     // 関連型 `識別子` の右辺の表記
    出どころ: 宣言の出どころ,
}

impl 型の定義 {
    pub fn new(型: 設計概念ノード, 出どころ: 宣言の出どころ) -> Self {
        Self { 型, 出どころ }
    }

    pub fn 型(&self) -> &設計概念ノード {
        &self.型
    }

    pub fn 出どころ(&self) -> &宣言の出どころ {
        &self.出どころ
    }
}

impl フィールドの型の表記の宣言 {
    pub fn new(持ち主: 設計概念の識別用情報, 表記: 型の表記, 出どころ: 宣言の出どころ) -> Self {
        Self { 持ち主, 表記, 出どころ }
    }

    pub fn 持ち主(&self) -> &設計概念の識別用情報 {
        &self.持ち主
    }

    pub fn 表記(&self) -> &型の表記 {
        &self.表記
    }

    pub fn 出どころ(&self) -> &宣言の出どころ {
        &self.出どころ
    }
}

impl エンティティの識別子の関連型の宣言 {
    pub fn new(エンティティ: 設計概念の識別用情報, 表記: 型の表記, 出どころ: 宣言の出どころ) -> Self {
        Self { エンティティ, 表記, 出どころ }
    }

    pub fn エンティティ(&self) -> &設計概念の識別用情報 {
        &self.エンティティ
    }

    pub fn 表記(&self) -> &型の表記 {
        &self.表記
    }

    pub fn 出どころ(&self) -> &宣言の出どころ {
        &self.出どころ
    }
}
