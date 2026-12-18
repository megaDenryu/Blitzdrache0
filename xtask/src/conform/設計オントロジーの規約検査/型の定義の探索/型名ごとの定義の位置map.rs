//! @explain @purpose 型名ごとの定義の位置Mapとは、走査したソースの全行を1度だけなめて組む、型名から `struct`・`enum` の定義の行の位置の並びを検索する表のことである。
//! 型の定義の探索は問いごとに同名の定義を集めるため、問いごとに全行をなめ直すと計算コストが問いの数と全行数の積に比例する。この表を構築時に1度だけ組み、問いは表を検索するだけにする。
//! 並びの順序は、ファイルの並び・行の昇順であり、全行を順になめた結果の順序と同じである。同じ行に同じ名前の `struct` と `enum` があっても行の位置は1件である。
//! 行が名前を名乗るかの判定は、`語として現れるか`(`行の照合.rs`)が `struct 名`・`enum 名` に対して行う判定と同じ規則(前が行頭・空白・`)`、名前が識別子として最後まで続く)である。

use std::collections::HashMap;

use super::super::行の照合::先頭の識別子;

/// @explain 定義の見出しの行1つの位置。走査したファイルの添字と、そのファイルの中の行の添字(0始まり)の組である。
#[derive(Debug, Clone, Copy)]
pub struct 定義の行の位置 {
    pub ファイルの添字: usize,
    pub 行の添字: usize,
}

pub struct 型名ごとの定義の位置Map {
    表: HashMap<String, Vec<定義の行の位置>>,
}

impl 型名ごとの定義の位置Map {
    /// @explain ソース一覧(ファイルごとの行の一覧)の全行をなめて表を組む。
    pub fn fromソース一覧<'a>(行一覧の並び: impl Iterator<Item = &'a [String]>) -> Self {
        let mut 表: HashMap<String, Vec<定義の行の位置>> = HashMap::new();
        for (ファイルの添字, 行一覧) in 行一覧の並び.enumerate() {
            for (行の添字, 行) in 行一覧.iter().enumerate() {
                for 型名 in 行が宣言する型名一覧(行) {
                    表.entry(型名).or_default().push(定義の行の位置 { ファイルの添字, 行の添字 });
                }
            }
        }
        Self { 表 }
    }

    /// @explain その型名の定義の行の位置の並び。型名が識別子でない(表を組んだ規則で読めない)ときは無しである。
    pub fn find(&self, 型名: &str) -> Option<&[定義の行の位置]> {
        if 型名.is_empty() || 先頭の識別子(型名) != 型名 {
            return None;
        }
        Some(self.表.get(型名).map_or(&[], Vec::as_slice))
    }
}

// @explain その行が `struct 名`・`enum 名` として名乗る型名。同じ名前は1回だけ返す。
fn 行が宣言する型名一覧(行: &str) -> Vec<String> {
    let mut 型名一覧: Vec<String> = Vec::new();
    for キーワード in ["struct ", "enum "] {
        for (位置, _) in 行.match_indices(キーワード) {
            let 前が境界 = 行[..位置].chars().next_back().is_none_or(|文字| 文字.is_whitespace() || 文字 == ')');
            if !前が境界 {
                continue;
            }
            let 型名 = 先頭の識別子(&行[位置 + キーワード.len()..]);
            if !型名.is_empty() && !型名一覧.contains(&型名) {
                型名一覧.push(型名);
            }
        }
    }
    型名一覧
}
