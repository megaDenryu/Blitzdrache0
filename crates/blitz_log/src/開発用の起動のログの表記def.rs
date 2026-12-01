use blitz_file::ファイル名;

/// 開発用の起動がログのファイル名の先頭に使う表記。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 開発用の起動のログの表記(&'static str);

impl 開発用の起動のログの表記 {
    /// 定数から作る。表記をファイル名に使えなければ、定数の評価でコンパイルが止まる。
    pub const fn from定数(表記: &'static str) -> Self {
        // 定数から作ったファイル名は文字列を借りているので、ここで破棄を省いても解放する資源はない。
        std::mem::forget(ファイル名::new(表記));
        Self(表記)
    }

    pub(crate) const fn 文字列(self) -> &'static str {
        self.0
    }
}
