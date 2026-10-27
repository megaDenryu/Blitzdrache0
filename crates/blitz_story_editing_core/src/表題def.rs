//! 章の表題。章に付ける題名であり、空でもよい。

/// 表題とは、章に付ける題名のことである。空でもよく、機械の検証を求めない(文章の良し悪しは人が決める)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 表題 {
    文字列: String,
}

impl 表題 {
    /// 文字列から表題を作る。
    pub fn new(文字列: String) -> Self {
        Self {
            文字列
        }
    }

    /// 表題の文字列。
    pub fn 文字列(&self) -> &str {
        &self.文字列
    }
}
