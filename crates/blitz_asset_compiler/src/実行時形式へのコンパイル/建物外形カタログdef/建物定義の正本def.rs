//! @explain 建物定義5件の正本。識別子・表示名・用途・規則・部品・ベイ構造・入口方向を1件として持つ。

use super::catalog::{ベイ構造, 建物定義の用途};
use super::建物の入口方向def::建物の入口方向;
use crate::実行時形式へのコンパイル::archetype_identity::原型の識別;
use crate::実行時形式へのコンパイル::world::組み立て規則の選択肢::姿の決まった建物Kind;

#[derive(Clone, Copy)]
pub(crate) struct 建物定義の正本 {
    pub 識別子: &'static str,
    pub 表示名: &'static str,
    pub 用途: 建物定義の用途,
    pub 規則: 姿の決まった建物Kind,
    pub ベイ: ベイ構造,
    pub 入口のローカル方向: 建物の入口方向,
}

pub(crate) fn 全定義() -> [建物定義の正本; 5] {
    [
        建物定義の正本::new("frame_two_story_skeleton", "二段に積んだ骨格", 建物定義の用途::骨格見本, 姿の決まった建物Kind::二段に積んだ骨格, 1, 1, 2),
        建物定義の正本::new("frame_two_bay_skeleton", "横に二ベイ継いだ骨格", 建物定義の用途::骨格見本, 姿の決まった建物Kind::横に二ベイ継いだ骨格, 2, 1, 1),
        建物定義の正本::new("frame_house_one_bay", "屋根を載せた一間四方の家", 建物定義の用途::家屋, 姿の決まった建物Kind::屋根を載せた一間四方の家, 1, 1, 1),
        建物定義の正本::new("frame_house_two_story", "屋根を載せた二段の家", 建物定義の用途::家屋, 姿の決まった建物Kind::屋根を載せた二段の家, 1, 1, 2),
        建物定義の正本::new("frame_house_chimney", "煙突を付けた一間四方の家", 建物定義の用途::家屋, 姿の決まった建物Kind::煙突を付けた一間四方の家, 1, 1, 1),
    ]
}
pub(crate) fn 識別子から建物定義を参照する(識別子: &str) -> Option<建物定義の正本> {
    全定義().into_iter().find(|定義| 定義.識別子 == 識別子)
}

/// @purpose 建物定義の正本が読む部品の識別を、重複なく並べる。安定IDとソース相対パスを裸のタプルへ剥がさないのは、どちらがどちらか添字でしか見分けられなくなるためである(`原型の識別`の冒頭コメント参照)。
pub(crate) fn 全建物の部品識別一覧() -> Vec<原型の識別> {
    let mut 一覧: Vec<原型の識別> = Vec::new();
    for 部品 in 全定義().into_iter().flat_map(|定義| 定義.規則.部品一覧()) {
        if !一覧.contains(部品) {
            一覧.push(*部品);
        }
    }
    一覧
}

impl 建物定義の正本 {
    fn new(識別子: &'static str, 表示名: &'static str, 用途: 建物定義の用途, 規則: 姿の決まった建物Kind, 横: u32, 奥: u32, 階: u32) -> Self {
        Self {
            識別子,
            表示名,
            用途,
            規則,
            ベイ: ベイ構造 { 横, 奥, 階 },
            入口のローカル方向: 建物の入口方向::南向き,
        }
    }
}
