use blitz_file::ファイル名;

/// 開発用の起動がログのファイル名の先頭に使う文字列。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 開発用の起動のログ名の先頭(&'static str);

impl 開発用の起動のログ名の先頭 {
    /// 定数から作る。ファイル名の規則を破る文字列を渡すと、定数の評価ではコンパイルが止まり、実行時の呼び出しでは panic する。
    pub const fn from定数(先頭の文字列: &'static str) -> Self {
        // 定数から作ったファイル名は文字列を借りているので、ここで破棄を省いても解放する資源はない。
        std::mem::forget(ファイル名::new(先頭の文字列));
        Self(先頭の文字列)
    }

    pub(crate) const fn 文字列(self) -> &'static str {
        self.0
    }
}
