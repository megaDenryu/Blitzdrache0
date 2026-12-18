//! @explain @purpose @rejected @see 部品ごとの配置表: 展開の結果。置いた順の並びを持ち、部品の種類ごとにまとめた眺めを答える。
//!
//! **部品ごとにまとめた眺めがそのまま描画対象の単位になる。** 100件ぶんの壁が1つの配置列に入ることで、
//! 発行数が件数に比例しなくなる。まとめた眺めの型は`部品ごとの配置def`が持つ。
//!
//! 蓄えるのを置いた順にするのは、手順の指示が親を置いた番号で指し、確認の側が「何番目に置いた部品か」を
//! 必要とするためである。まとめた形だけを蓄えると、同じ部品が複数置かれたときにどれが何番目かを取り出せない。
//! まとめる操作は蓄えた一覧から毎回作る。置いた件数は高々数十であり、作り直す計算コストは問題にならない。
//! 参照: `_doc/設計/部品カタログと接合点.md`「設計の核心」

use blitz_engine::個体配置;

use super::super::part::部品ID;
use super::部品ごとの配置def::部品ごとの配置;

#[derive(Debug, Clone, PartialEq)]
pub struct 置いた配置 {
    識別子: 部品ID,
    配置: 個体配置,
}

impl 置いた配置 {
    pub fn 識別子(&self) -> &部品ID {
        &self.識別子
    }

    pub fn 配置(&self) -> 個体配置 {
        self.配置
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct 部品ごとの配置List {
    置いた順: Vec<置いた配置>,
}

impl 部品ごとの配置List {
    pub(super) fn empty() -> Self {
        Self { 置いた順: Vec::new() }
    }

    pub(super) fn 配置を1件足す(&mut self, 識別子: 部品ID, 配置: 個体配置) {
        self.置いた順.push(置いた配置 { 識別子, 配置 });
    }

    /// @contract 置いた順の一覧。手順の指示が指す番号と添字が一致する。
    pub fn 置いた順(&self) -> &[置いた配置] {
        &self.置いた順
    }

    /// @explain @contract 部品の種類ごとにまとめた眺め。順序は最初に置かれた順である。**これが描画対象の単位になる。**
    pub fn 項目一覧(&self) -> Vec<部品ごとの配置> {
        let mut 一覧: Vec<部品ごとの配置> = Vec::new();
        for 置いた1件 in &self.置いた順 {
            match 一覧.iter_mut().find(|項目| 項目.識別子() == 置いた1件.識別子()) {
                Some(項目) => 項目.配置を1件足す(置いた1件.配置()),
                None => {
                    let mut 項目 = 部品ごとの配置::from識別子(置いた1件.識別子().clone());
                    項目.配置を1件足す(置いた1件.配置());
                    一覧.push(項目);
                }
            }
        }
        一覧
    }

    /// @explain 描画対象の数になる値。部品の種類数であり、置いた個体の数ではない。
    pub fn 部品の種類数(&self) -> usize {
        self.項目一覧().len()
    }

    pub fn 配置の総数(&self) -> usize {
        self.置いた順.len()
    }
}
