//! 仕様カラムを作るときに、同じ型の欄を名前で指定する材料。

use blitz_design::{MParameter, M不変Data};

/// 仕様カラムの欄Parameterとは、仕様カラムを構築するための全ての欄のことである。
#[derive(Debug, Clone)]
pub enum 仕様カラムの欄Parameter {
    /// 全ての欄を一度に指定する。
    全て {
        /// 列のキー。
        キー: String,
        /// 列の型の名前。
        型の名前: String,
        /// 列の接頭辞。
        接頭辞: Option<String>,
        /// 列挙の選択肢。
        列挙の選択肢: Option<Vec<String>>,
    },
}

impl M不変Data for 仕様カラムの欄Parameter {}
impl MParameter for 仕様カラムの欄Parameter {}
