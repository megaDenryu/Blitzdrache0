//! 型ごとの計測値と、ファイル別の観測からの集計。
//! 型は定義ファイルと型名の組(`型の所在`)で識別するため、同じ名前の型が別の場所にあれば別々に数える。

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::attribution_input::引き当ての材料;
use super::definition_index::定義の索引;
use super::file_observation::ファイルの観測;
use super::impl_attribution::定義の候補が複数ある実装ブロック;
use super::location_declarations::所在に現れた宣言List;
use super::measurement_table::所在ごとの計測Map;
use super::observation::観測;
use super::type_location::型の所在;

pub struct 型計測 {
    pub 所在: 型の所在,
    pub 宣言: 所在に現れた宣言List,
    pub 実装ファイル一覧: BTreeSet<PathBuf>,
    pub メソッド総数: usize,
}

impl 型計測 {
    pub fn 所在だけで始める(所在: 型の所在) -> Self {
        Self {
            所在,
            宣言: 所在に現れた宣言List::empty(),
            実装ファイル一覧: BTreeSet::new(),
            メソッド総数: 0,
        }
    }

    /// 宣言が持つ数。構造体ならフィールド数、列挙なら選択肢の数であり、宣言が走査に現れない型は0とする。
    /// 同じ所在に定義が複数あるときは最も大きい件数を採り、大きい定義を小さい定義で覆わない。
    pub fn 宣言の件数(&self) -> usize {
        self.宣言.最も大きい件数()
    }

    /// 降順に並べるための比較鍵。implの分散ファイル数を最優先し、次に宣言の件数、最後にメソッド総数で比べる。
    /// 分散ファイル数を先頭に置くのは、privateフィールドへ触れるファイルの数がそのまま責務の広がりを表すためである。
    pub fn 比較鍵(&self) -> (usize, usize, usize) {
        (self.実装ファイル一覧.len(), self.宣言の件数(), self.メソッド総数)
    }
}

/// 走査範囲の全ファイルから得た計測の一式。引き当てられなかったimplブロックを一緒に返すのは、
/// 解析できなかった入力を黙って対象から外さないためである。
pub struct 走査範囲の型計測 {
    pub 型ごとの計測一覧: Vec<型計測>,
    pub 定義の候補を1つに絞れなかった実装ブロック一覧: Vec<定義の候補が複数ある実装ブロック>,
}

pub fn 集計する(ファイル別観測: &[ファイルの観測]) -> 走査範囲の型計測 {
    let 索引 = 定義の索引::fromファイル別の観測(ファイル別観測);
    let mut 計測表 = 所在ごとの計測Map::empty();
    for ファイル in ファイル別観測 {
        for 観測 in &ファイル.観測一覧 {
            match 観測 {
                観測::型定義 { 型名, 分量 } => {
                    計測表.型定義を取り込む(型の所在::from走査したファイル(&ファイル.パス, 型名), *分量);
                }
                観測::実装ブロック { 自己型の経路, メソッド数 } => {
                    let 材料 = 引き当ての材料::new(&ファイル.パス, 自己型の経路, &ファイル.取り込みの索引);
                    計測表.実装ブロックを取り込む(索引.find実装ブロックの所在(&材料), &ファイル.パス, *メソッド数);
                }
            }
        }
    }
    計測表.分量の降順へ並べて閉じる()
}
