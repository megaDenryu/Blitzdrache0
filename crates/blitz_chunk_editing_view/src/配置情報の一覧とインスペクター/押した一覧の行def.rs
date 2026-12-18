//! @explain @purpose @see 押した一覧の行: 一覧のパネルで押した行を、共有している行のListと、その中の行の添字で指す値。
//! 一覧のパネルの行の部品は、押したときの変更を描画のたびに値として受け取る。行ごとに対象の識別子をコピーすると描画のたびに全部の行の識別子を複製するため、行のListの `Arc` と添字だけを運び、選び直すときに初めて対象を取り出す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「一覧のパネル」の4。

use std::sync::Arc;

use blitz_chunk_editing_core::{共有される配置情報の一覧の行List, 選んでいる配置情報};
use blitz_design::{MValueObject, M不変Data};

/// @explain 押した一覧の行とは、一覧のパネルが出している共有の行のListと、押した行のそのListの中の添字の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 押した一覧の行 {
    行list: Arc<共有される配置情報の一覧の行List>,
    添字: usize,
}

impl M不変Data for 押した一覧の行 {}
impl MValueObject for 押した一覧の行 {}

impl 押した一覧の行 {
    pub fn new(行list: Arc<共有される配置情報の一覧の行List>, 添字: usize) -> Self {
        Self { 行list, 添字 }
    }

    /// @explain 押した行が指す物。添字がListの外なら無い。
    pub fn 対象(&self) -> Option<&選んでいる配置情報> {
        self.行list.行list().行list().get(self.添字).map(|行| 行.対象())
    }
}
