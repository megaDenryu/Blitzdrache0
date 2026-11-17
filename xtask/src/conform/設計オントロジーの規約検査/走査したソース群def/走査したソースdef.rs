//! 1つのソースのパスとコードだけの行を所有する値。行の位置を保ち、借りる側へ同じパスと行を渡す。

use std::path::{Path, PathBuf};

pub struct 走査したソース {
    パス: PathBuf,
    行list: Vec<String>,
}

impl 走査したソース {
    pub fn fromパスと行list(パス: PathBuf, 行list: Vec<String>) -> Self {
        Self { パス, 行list }
    }

    pub fn パス(&self) -> &Path {
        &self.パス
    }

    pub fn 行list(&self) -> &[String] {
        &self.行list
    }
}
