//! 仕様カラムを作るときに、同じ型の欄を名前で指定する材料。

use blitz_design::M不変Data;

/// 仕様カラムの欄Parameterとは、仕様カラムを構築するための全ての欄のことである。接頭辞と列挙の選択肢は、列によって無いことがあるため Option で持つ。
#[derive(Debug, Clone)]
pub struct 仕様カラムの欄Parameter {
    /// 列のキー。
    pub キー: String,
    /// 列の型の名前。
    pub 型の名前: String,
    /// 列の接頭辞。
    pub 接頭辞: Option<String>,
    /// 列挙の選択肢。
    pub 列挙の選択肢: Option<Vec<String>>,
}

impl M不変Data for 仕様カラムの欄Parameter {}
