//! @explain 行数の記録のlist。ファイルのパスから記録を探す。同じファイルの記録が2つあるときは、先の記録を使い、後の記録を重なりとして返す。

use super::error::記録の行のparseError;
use super::行数の記録def::行数の記録;
use crate::conform::走査した原文の一覧::斜線で揃えたパス;

pub struct 行数の記録List {
    記録list: Vec<行数の記録>,
}

impl 行数の記録List {
    pub const fn empty() -> Self {
        Self { 記録list: Vec::new() }
    }

    pub fn try_追加する(&mut self, 記録: 行数の記録) -> Result<(), 記録の行のparseError> {
        if self.findパスの記録(記録.パス()).is_some() {
            return Err(記録の行のparseError::記録が重なる { 先: 記録.パス().to_string() });
        }
        self.記録list.push(記録);
        Ok(())
    }

    pub fn findパスの記録(&self, パス: &斜線で揃えたパス) -> Option<&行数の記録> {
        self.記録list.iter().find(|記録| 記録.パス() == パス)
    }

    pub fn 記録list(&self) -> &[行数の記録] {
        &self.記録list
    }
}
