//! 置いた順の部品と、その部品を配置で写した箱の対応。担当するのは、展開の結果と読み取った境界箱を突き合わせて
//! 「何番目に置いた部品の、群ローカルでの箱」を答えることである。
//!
//! 置いた順で持つのは、手順の指示が親を置いた番号で指すためである。部品の種類ごとにまとめた眺めからは、
//! 同じ部品が複数置かれたときにどれが何番目かを取り出せない。

use std::collections::BTreeMap;

use blitz_assembly::{群ローカルの箱, 部品ごとの配置List, 部品の境界箱};

pub struct 部品ごとの箱 {
    置いた順の部品の識別子list: Vec<String>,
    置いた順の箱list: Vec<Option<群ローカルの箱>>,
}

impl 部品ごとの箱 {
    pub fn from配置表と箱の表(配置表: &部品ごとの配置List, 箱の表: &BTreeMap<String, 部品の境界箱>) -> Self {
        let mut 置いた順の部品の識別子list = Vec::with_capacity(配置表.置いた順().len());
        let mut 置いた順の箱list = Vec::with_capacity(配置表.置いた順().len());
        for 置いた1件 in 配置表.置いた順() {
            let 文字列 = 置いた1件.識別子().文字列().to_string();
            置いた順の箱list.push(箱の表.get(&文字列).map(|箱| 箱.calc配置で写した群ローカルの箱(&置いた1件.配置())));
            置いた順の部品の識別子list.push(文字列);
        }
        Self {
            置いた順の部品の識別子list, 置いた順の箱list
        }
    }

    pub fn 番号の部品の識別子(&self, 番号: usize) -> String {
        self.置いた順の部品の識別子list.get(番号).cloned().unwrap_or_else(|| "(置かれていない)".to_string())
    }

    pub fn 番号に対応する箱を参照する(&self, 番号: usize) -> Option<群ローカルの箱> {
        self.置いた順の箱list.get(番号).copied().flatten()
    }
}
