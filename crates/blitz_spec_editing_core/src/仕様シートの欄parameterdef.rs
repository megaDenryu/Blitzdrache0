//! 仕様シートを作るときに、同じ型の欄を名前で指定する材料。

use crate::{仕様バリアント, 値オブジェクト定義};

use blitz_design::{MParameter, M不変Data};

/// 仕様シートの欄Parameterとは、仕様シートを構築するための全ての欄のことである。
#[derive(Debug, Clone)]
pub enum 仕様シートの欄Parameter {
    /// 全ての欄を一度に指定する。
    全て {
        /// シートの識別子。
        識別子: String,
        /// シート名。
        シート名: String,
        /// 共用体名。
        共用体名: String,
        /// シートの説明。
        説明: String,
        /// 値オブジェクトの並び。
        値オブジェクトlist: Vec<値オブジェクト定義>,
        /// バリアントの並び。
        バリアントlist: Vec<仕様バリアント>,
    },
}

impl M不変Data for 仕様シートの欄Parameter {}
impl MParameter for 仕様シートの欄Parameter {}
