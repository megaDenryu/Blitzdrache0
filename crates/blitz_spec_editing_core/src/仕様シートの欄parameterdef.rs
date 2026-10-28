//! 仕様シートを作るときに、同じ型の欄を名前で指定する材料。

use crate::{仕様バリアント, 値オブジェクト定義};

use blitz_design::{MParameter, M不変Data};

/// 仕様シートの欄Parameterとは、仕様シートを構築するための全ての欄のことである。
#[derive(Debug, Clone)]
pub struct 仕様シートの欄Parameter {
    /// シートの識別子。
    pub 識別子: String,
    /// シート名。
    pub シート名: String,
    /// 共用体名。
    pub 共用体名: String,
    /// シートの説明。
    pub 説明: String,
    /// 値オブジェクトの並び。
    pub 値オブジェクトlist: Vec<値オブジェクト定義>,
    /// バリアントの並び。
    pub バリアントlist: Vec<仕様バリアント>,
}

impl M不変Data for 仕様シートの欄Parameter {}
impl MParameter for 仕様シートの欄Parameter {}
